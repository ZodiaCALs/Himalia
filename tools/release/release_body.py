#!/usr/bin/env python3
"""Render GitHub Release body Markdown from release notes and SHA256SUMS.txt."""
from __future__ import annotations
import argparse
from pathlib import Path

def parse_checksums(path: Path) -> list[tuple[str, str]]:
    entries: list[tuple[str, str]] = []
    if not path.exists():
        return entries
    for raw_line in path.read_text(encoding="utf-8").splitlines():
        line = raw_line.strip()
        if not line:
            continue
        parts = line.split(maxsplit=1)
        if len(parts) == 2:
            entries.append((parts[1].lstrip("*").strip(), parts[0]))
    return entries

def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--notes", type=Path, default=Path("docs/releases/v0.0.1.md"))
    parser.add_argument("--checksums", type=Path, default=Path("SHA256SUMS.txt"))
    parser.add_argument("--output", type=Path, default=None)
    args = parser.parse_args()
    checksums = parse_checksums(args.checksums)
    sections = [args.notes.read_text(encoding="utf-8").rstrip(), "\n## Checksums (`SHA-256`)\n"]
    if checksums:
        sections.extend(["| Artifact | SHA-256 |", "| :--- | :--- |"])
        sections.extend(f"| `{fn}` | `{dg}` |" for fn, dg in checksums)
    else:
        sections.append("No artifacts found in `SHA256SUMS.txt`.")
    body = "\n".join(sections).rstrip() + "\n"
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(body, encoding="utf-8", newline="\n")
    else:
        print(body, end="")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
