#!/usr/bin/env python3
"""Generate a deterministic SHA-256 manifest for distributable artifacts."""

from __future__ import annotations

import argparse
import hashlib
import os
from pathlib import Path


CHUNK_SIZE = 1024 * 1024
MANIFEST_NAME = "SHA256SUMS"


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(CHUNK_SIZE), b""):
            digest.update(chunk)
    return digest.hexdigest()


def collect_files(root: Path, manifest: Path) -> list[Path]:
    files: list[Path] = []
    manifest_resolved = manifest.resolve()

    for current, directories, filenames in os.walk(root, followlinks=False):
        current_path = Path(current)
        directories[:] = sorted(
            name for name in directories
            if not name.startswith(".") and not (current_path / name).is_symlink()
        )

        for filename in sorted(filenames):
            candidate = current_path / filename
            if candidate.is_symlink() or not candidate.is_file():
                continue
            if candidate.resolve() == manifest_resolved:
                continue
            relative = candidate.relative_to(root)
            if "\n" in relative.as_posix() or "\r" in relative.as_posix():
                raise ValueError(f"Nome de arquivo não suportado no manifesto: {relative!s}")
            files.append(candidate)

    return sorted(files, key=lambda item: item.relative_to(root).as_posix())


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Gera SHA256SUMS para os arquivos de uma pasta de distribuição."
    )
    parser.add_argument(
        "directory",
        nargs="?",
        type=Path,
        default=Path("dist"),
        help="Pasta com os artefatos (padrão: dist).",
    )
    parser.add_argument(
        "--output",
        type=Path,
        default=None,
        help="Caminho do manifesto (padrão: <pasta>/SHA256SUMS).",
    )
    args = parser.parse_args()

    root = args.directory.resolve()
    if not root.is_dir():
        parser.error(f"A pasta de artefatos não existe: {root}")

    manifest = args.output.resolve() if args.output else root / MANIFEST_NAME
    files = collect_files(root, manifest)
    if not files:
        parser.error(f"Nenhum artefato regular encontrado em: {root}")

    lines = [
        f"{sha256_file(path)}  {path.relative_to(root).as_posix()}"
        for path in files
    ]
    manifest.parent.mkdir(parents=True, exist_ok=True)
    temporary = manifest.with_name(manifest.name + ".tmp")
    temporary.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    temporary.replace(manifest)

    print(f"Manifesto criado: {manifest}")
    print(f"Arquivos verificados: {len(files)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
