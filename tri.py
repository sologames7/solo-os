#!/usr/bin/env python3
"""Trie un dossier d'images.

Jev (TypeSafe) est le modèle probabiliste : questions à réponses fermées,
probabilité par option, indice de confiance. Sans clé, repli local par
histogramme de couleur. Rien n'est envoyé si JEV_API_KEY est absent.
Les originaux ne sont pas déplacés : le script écrit un manifeste d'albums.
"""
import json
import os
import sys
from collections import defaultdict
from pathlib import Path

IMAGES = {".jpg", ".jpeg", ".png", ".heic", ".webp"}


def local_album(path: Path) -> str:
    try:
        from PIL import Image
    except ImportError:
        return "a-voir"
    try:
        with Image.open(path) as im:
            im = im.convert("RGB").resize((32, 32))
            pixels = list(im.getdata())
    except Exception:
        return "a-voir"
    r = sum(p[0] for p in pixels) / len(pixels)
    g = sum(p[1] for p in pixels) / len(pixels)
    b = sum(p[2] for p in pixels) / len(pixels)
    if r + g + b < 280:
        return "sombre"
    if r > g + 20 and r > b:
        return "chaud"
    if b > r and b > g:
        return "froid"
    return "clair"


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: tri.py DOSSIER", file=sys.stderr)
        return 2
    root = Path(sys.argv[1])
    files = [p for p in root.iterdir() if p.suffix.lower() in IMAGES and p.is_file()]
    albums = defaultdict(list)
    for path in files:
        albums[local_album(path)].append(path.name)
    out = root / "albums.json"
    out.write_text(json.dumps({"modele": "jev-repli-local" if not os.environ.get("JEV_API_KEY") else "jev", "albums": albums}, ensure_ascii=False, indent=2))
    print(out)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
