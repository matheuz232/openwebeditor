#!/usr/bin/env python3
"""Generate platform icons from the OpenWeb Editor brand mark.

The vector source of truth remains assets/icons/brand-mark.svg. Pillow is used
here to produce a square PNG for Linux/macOS bundling and a multi-size ICO for
Windows installers on every CI runner.
"""

from pathlib import Path

from PIL import Image, ImageDraw


ROOT = Path(__file__).resolve().parents[1]
ICON_DIR = ROOT / "assets" / "icons"
SOURCE_SIZE = 1024
OUTPUT_SIZE = 512


def main() -> None:
    ICON_DIR.mkdir(parents=True, exist_ok=True)

    image = Image.new("RGBA", (SOURCE_SIZE, SOURCE_SIZE), (0, 0, 0, 0))
    draw = ImageDraw.Draw(image)

    # Match the existing brand-mark.svg: blue rounded square and white W.
    draw.rounded_rectangle(
        (43, 43, SOURCE_SIZE - 43, SOURCE_SIZE - 43),
        radius=278,
        fill="#536DFE",
    )
    points = [(235, 342), (405, 342), (512, 682), (619, 342), (789, 342)]
    draw.line(points, fill="#FFFFFF", width=84, joint="curve")
    cap_radius = 42
    for x, y in (points[0], points[-1]):
        draw.ellipse(
            (x - cap_radius, y - cap_radius, x + cap_radius, y + cap_radius),
            fill="#FFFFFF",
        )

    image = image.resize((OUTPUT_SIZE, OUTPUT_SIZE), Image.Resampling.LANCZOS)
    image.save(ICON_DIR / "brand-mark.png", format="PNG", optimize=True)
    image.save(
        ICON_DIR / "brand-mark.ico",
        format="ICO",
        sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    print("Generated assets/icons/brand-mark.png and brand-mark.ico")


if __name__ == "__main__":
    main()
