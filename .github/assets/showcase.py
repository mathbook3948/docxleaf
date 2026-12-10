#!/usr/bin/env python3
"""Remake the README example: a section of Docx4j_GettingStarted.docx and its Markdown.

Run from the repository root:

    python3 .github/assets/showcase.py

Docx4j_GettingStarted.docx is docx4j's own guide, "Docx4j - Getting Started",
taken unchanged from https://github.com/plutext/docx4j (docs/, commit
568acb417123) under the Apache License 2.0.

The script prints the section "A word about Jaxb" as LibreOffice lays it out,
over two pages, into showcase.png, with `soffice` from LibreOffice, `pdftotext`
and `pdftoppm` from Poppler, and `convert` from ImageMagick. It then prints
the Markdown that the `to_markdown` example gives for the same section, cut
from the whole document's output without changes. Both READMEs must hold that
Markdown in their example cell, which `mise run check` checks, so paste it in
when it changes.
"""

import pathlib
import re
import subprocess
import sys
import tempfile

ASSETS = pathlib.Path(__file__).resolve().parent
ROOT = ASSETS.parent.parent
DOCX = ASSETS / "Docx4j_GettingStarted.docx"
PNG = ASSETS / "showcase.png"
FIRST = "A word about Jaxb"
NEXT = "Using docx4j via Maven"
DPI = 144


def lines(pdf):
    """Each text line of the PDF as (page, top, bottom, left, right, text), in points."""
    xhtml = subprocess.run(
        ["pdftotext", "-bbox-layout", str(pdf), "-"], check=True, capture_output=True, text=True
    ).stdout
    found = []
    for page, body in enumerate(xhtml.split("<page ")[1:], start=1):
        for line in re.finditer(r'<line xMin="([^"]+)" yMin="([^"]+)" xMax="([^"]+)" yMax="([^"]+)">(.*?)</line>', body, re.S):
            words = " ".join(re.findall(r">([^<]*)</word>", line.group(5)))
            left, top, right, bottom = (float(line.group(i)) for i in range(1, 5))
            found.append((page, top, bottom, left, right, words))
    return found


def picture(folder):
    subprocess.run(
        ["soffice", "--headless", "--convert-to", "pdf", "--outdir", str(folder), str(DOCX)],
        check=True,
        capture_output=True,
    )
    pdf = folder / DOCX.with_suffix(".pdf").name
    found = lines(pdf)
    start = next(line for line in found if line[5] == FIRST)
    end = next(line for line in found if line[5] == NEXT)
    shown = [
        line
        for line in found
        if (line[0], line[1]) >= (start[0], start[1])
        and (line[0], line[1]) < (end[0], end[1])
        and not line[5].isdigit()
    ]
    scale = DPI / 72
    left = int((min(line[3] for line in shown) - 16) * scale)
    width = int((max(line[4] for line in shown) + 16) * scale) - left
    parts = []
    for page in range(start[0], end[0] + 1):
        body = [line for line in shown if line[0] == page]
        stem = folder / f"page-{page}"
        subprocess.run(
            ["pdftoppm", "-png", "-r", str(DPI), "-f", str(page), "-l", str(page), "-singlefile", str(pdf), str(stem)],
            check=True,
        )
        crop = folder / f"crop-{page}.png"
        top = int((min(line[1] for line in body) - 16) * scale)
        height = int((max(line[2] for line in body) + 16) * scale) - top
        subprocess.run(
            ["convert", f"{stem}.png", "-crop", f"{width}x{height}+{left}+{top}", "+repage", str(crop)], check=True
        )
        parts.append(str(crop))
    # A grey rule marks where the next page begins.
    for later in parts[1:]:
        subprocess.run(
            ["convert", later, "-background", "#d0d7de", "-gravity", "north", "-splice", "0x3", later], check=True
        )
    subprocess.run(
        ["convert", *parts, "-append", "-bordercolor", "#d0d7de", "-border", "1", "-strip", str(PNG)], check=True
    )


def section(markdown):
    """The lines of the Markdown from the FIRST heading up to the NEXT one."""
    start = next(i for i, line in enumerate(markdown) if line.startswith("## ") and line.endswith(FIRST))
    end = next(i for i, line in enumerate(markdown) if line.startswith("## ") and line.endswith(NEXT))
    return "\n".join(markdown[start:end]).strip() + "\n"


def main():
    with tempfile.TemporaryDirectory() as temporary:
        picture(pathlib.Path(temporary))
    markdown = subprocess.run(
        ["cargo", "run", "--quiet", "--release", "--example", "to_markdown", "--", str(DOCX)],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    sys.stdout.write(section(markdown.split("\n")))


if __name__ == "__main__":
    main()
