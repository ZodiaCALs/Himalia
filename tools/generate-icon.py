#!/usr/bin/env python3
"""Generate Himalia calligraphic brushstroke brand icons (SVG + Pillow PNG/ICO)."""
from __future__ import annotations
import argparse
from pathlib import Path

BRUSH = {
    "c1": "M5.3 11.9 C5.4 11.1, 6.2 10.7, 7.1 10.8 C9.2 11.0, 11.1 11.0, 12.6 11.2 C13.1 11.3, 13.3 11.6, 13.1 11.9 C12.8 12.2, 11.2 12.4, 9.1 12.5 C7.2 12.6, 5.2 12.6, 5.3 11.9 Z",
    "c2": "M6.8 15.8 C6.9 15.0, 7.7 14.7, 8.8 14.8 C10.8 15.0, 12.9 15.1, 14.3 15.4 C14.8 15.5, 14.9 15.8, 14.6 16.0 C14.1 16.3, 12.1 16.5, 9.9 16.5 C8.0 16.5, 6.7 16.5, 6.8 15.8 Z",
    "c3": "M5.5 19.6 C5.7 18.9, 6.5 18.7, 7.5 18.8 C9.1 18.9, 10.7 19.0, 11.9 19.3 C12.3 19.4, 12.4 19.7, 12.1 19.9 C11.6 20.1, 9.9 20.2, 8.1 20.2 C6.4 20.2, 5.4 20.2, 5.5 19.6 Z",
    "env": "M7.1 22.8 C7.7 23.6, 8.9 24.4, 11.0 24.5 L21.7 24.5 C23.7 24.5, 25.4 23.2, 25.6 21.1 L25.8 13.7 C25.8 12.8, 25.2 12.3, 24.6 12.5 C24.1 12.7, 23.9 13.3, 23.9 14.1 L23.7 20.8 C23.6 22.0, 22.7 22.7, 21.4 22.7 L11.1 22.7 C9.4 22.7, 8.3 22.3, 7.6 21.9 C7.0 21.7, 6.6 22.2, 7.1 22.8 Z",
    "chev": "M13.2 11.5 C13.5 10.9, 14.3 10.8, 15.0 11.3 C16.3 12.3, 17.6 13.7, 18.6 15.1 C19.1 15.7, 19.1 16.4, 18.5 17.0 C17.3 18.3, 15.7 19.7, 14.2 20.7 C13.6 21.1, 13.0 20.8, 13.1 20.2 C13.2 19.7, 13.8 19.1, 14.5 18.5 C15.4 17.7, 16.3 16.8, 16.9 16.1 C16.2 15.2, 15.0 13.9, 13.8 12.8 C13.2 12.3, 13.0 11.9, 13.2 11.5 Z",
    "wing": "M18.3 16.0 C18.3 15.5, 18.7 15.1, 19.4 14.8 C21.1 14.0, 22.8 13.1, 24.4 12.3 C25.0 12.0, 25.6 12.3, 25.6 12.9 C25.6 13.4, 25.1 13.8, 24.3 14.2 C22.7 15.0, 21.0 15.9, 19.5 16.6 C18.8 16.9, 18.3 16.6, 18.3 16.0 Z",
    "orb": "M5.5 9.9 C7.9 7.6, 11.8 6.0, 16.1 5.8 C18.6 5.7, 20.7 6.1, 22.1 6.7 C22.5 6.9, 22.5 7.4, 22.0 7.6 C20.3 7.4, 18.2 7.2, 16.0 7.4 C12.2 7.7, 8.9 9.0, 6.7 10.7 C6.0 11.2, 5.1 10.4, 5.5 9.9 Z",
    "moon": "M24.2 6.2 C25.4 6.1, 26.5 7.0, 26.4 8.2 C26.3 9.4, 25.1 10.2, 23.9 9.9 C22.8 9.6, 22.2 8.6, 22.4 7.5 C22.6 6.6, 23.3 6.2, 24.2 6.2 Z",
}
OP = {"c1":"0.96","c2":"0.86","c3":"0.70","env":"0.95","chev":"0.98","wing":"0.94","orb":"0.88","moon":"0.98"}

def strokes(fill: str) -> str:
    return "\n".join(f'    <path d="{BRUSH[k]}" opacity="{OP[k]}"/>' for k in ("c1","c2","c3","env","chev","wing","orb","moon"))

def build_indigo() -> str:
    return f'''<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32" width="1024" height="1024">
  <defs><linearGradient id="bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="#2B3D6B"/><stop offset="100%" stop-color="#495E96"/></linearGradient></defs>
  <rect width="32" height="32" rx="8.6" fill="url(#bg)"/>
  <g fill="#FAF7F0">
{strokes("#FAF7F0")}
  </g>
</svg>
'''

def main() -> int:
    p = argparse.ArgumentParser()
    p.add_argument("--out-dir", type=Path, default=Path("assets/icons"))
    p.add_argument("--no-raster", action="store_true")
    args = p.parse_args()
    args.out_dir.mkdir(parents=True, exist_ok=True)
    (args.out_dir / "himalia-brush-indigo.svg").write_text(build_indigo(), encoding="utf-8", newline="\n")
    print(f"wrote {args.out_dir / 'himalia-brush-indigo.svg'}")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
