#!/usr/bin/env python3
"""Local, offline-after-first-download background removal for OpenWeb Editor."""
import argparse
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageOps


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("input", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--model", choices=(
        "birefnet-general",
        "birefnet-portrait",
        "birefnet-general-lite",
    ), default="birefnet-general")
    parser.add_argument("--refine-edges", action="store_true")
    parser.add_argument("--mask-expand", type=int, default=0)
    parser.add_argument("--mask-feather", type=int, default=0)
    parser.add_argument("--mask-strokes", type=Path, default=None)
    args = parser.parse_args()

    if not args.input.is_file():
        raise FileNotFoundError(f"Imagem de entrada não encontrada: {args.input}")

    with Image.open(args.input) as opened:
        source = ImageOps.exif_transpose(opened).convert("RGBA")

    if args.mask_strokes is not None:
        # Manual edits operate on the existing cutout and never rerun the AI.
        import json
        if not args.mask_strokes.is_file():
            raise FileNotFoundError("Arquivo temporário dos traços não encontrado.")
        if args.mask_strokes.stat().st_size > 16 * 1024 * 1024:
            raise ValueError("O histórico de pincel excede o limite de 16 MB.")
        strokes = json.loads(args.mask_strokes.read_text(encoding="utf-8"))
        if not isinstance(strokes, list) or not strokes:
            raise ValueError("O histórico de pincel está vazio ou inválido.")
        if len(strokes) > 200_000:
            raise ValueError("Há traços demais para uma única aplicação.")
        alpha = source.getchannel("A")
        draw = ImageDraw.Draw(alpha)
        previous = None
        for stroke in strokes:
            if not isinstance(stroke, dict):
                raise ValueError("Um dos pontos do pincel está inválido.")
            x = round(max(0, min(10000, int(stroke["x"]))) / 10000 * source.width)
            y = round(max(0, min(10000, int(stroke["y"]))) / 10000 * source.height)
            brush_size = max(1, min(240, int(stroke["brush_size"])))
            display_width = max(1, int(stroke["display_width"]))
            radius = max(1, round(brush_size * source.width / display_width / 2))
            fill = 0 if bool(stroke["erase"]) else 255
            current = (x, y, radius, fill)
            if previous is not None and not bool(stroke.get("start", False)) and previous[3] == fill:
                draw.line((previous[0], previous[1], x, y), fill=fill,
                          width=max(1, radius + radius), joint="curve")
            draw.ellipse((x-radius, y-radius, x+radius, y+radius), fill=fill)
            previous = current
        result = source.copy()
        result.putalpha(alpha)
    else:
        # Import the segmentation engine only when generating a new cutout. Manual
        # mask edits need Pillow alone and do not load the model runtime.
        from rembg import new_session, remove
        # The first invocation downloads the selected ONNX weights. They are cached
        # by rembg and reused for subsequent images.
        session = new_session(args.model)
        options = {}
        if args.refine_edges:
            options.update({
                "alpha_matting": True,
                "alpha_matting_foreground_threshold": 240,
                "alpha_matting_background_threshold": 10,
                "alpha_matting_erode_size": 10,
            })

        result = remove(source, session=session, **options).convert("RGBA")
        alpha = result.getchannel("A")
        expand = max(-40, min(40, args.mask_expand))
        if expand:
            kernel = abs(expand) * 2 + 1
            operation = ImageFilter.MaxFilter if expand > 0 else ImageFilter.MinFilter
            alpha = alpha.filter(operation(kernel))
        feather = max(0, min(20, args.mask_feather))
        if feather:
            alpha = alpha.filter(ImageFilter.GaussianBlur(radius=feather))
        result.putalpha(alpha)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    result.save(args.output, format="PNG", optimize=True)
    print(f"OK:{result.width}x{result.height}")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as exc:
        print(f"ERRO: {exc}", file=sys.stderr)
        raise SystemExit(1)
