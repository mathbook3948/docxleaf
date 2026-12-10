#!/usr/bin/env python3
"""Rebuild the README showcase: a sample DOCX beside the Markdown docxleaf gives for it.

Run from the repository root, with python-docx and markdown-it-py installed:

    python3 .github/assets/showcase.py

It writes, next to itself:

- showcase.docx, built with python-docx, whose default template carries Word's
  own styles and numbering. Its text is made up for this example.
- showcase.md, the unedited output of the `to_markdown` example for that file.
  `mise run check` fails when it differs from what docxleaf gives now.
- showcase-light.png and showcase-dark.png, the first page as LibreOffice
  prints it beside that Markdown in GitHub's style, in each theme.

The pictures need LibreOffice (`soffice`), `pdftoppm` from Poppler, `convert`
from ImageMagick, and a Chromium or Chrome binary, taken from $CHROME or else
`chromium`.
"""

import base64
import datetime
import html
import os
import pathlib
import subprocess
import tempfile
import zipfile

from docx import Document
from docx.enum.text import WD_ALIGN_PARAGRAPH
from docx.oxml import OxmlElement
from docx.oxml.ns import qn
from docx.shared import Inches, Pt, RGBColor
from markdown_it import MarkdownIt

ASSETS = pathlib.Path(__file__).resolve().parent
ROOT = ASSETS.parent.parent
DOCX = ASSETS / "showcase.docx"
MARKDOWN = ASSETS / "showcase.md"

BUDGET = [
    ("Hotel", "120", "180", "Two nights by the station"),
    ("Meals", "60", "90", "Lunch and dinner"),
    ("Train", "50", "50", "Round trip"),
]


def merge_down(cell):
    """Mark a cell as continuing the cell above it (w:vMerge)."""
    properties = cell._tc.get_or_add_tcPr()
    merge = OxmlElement("w:vMerge")
    properties.append(merge)
    return merge


def hyperlink(paragraph, text, url):
    """Append a w:hyperlink to an external address, drawn the way Word draws links."""
    relationship = paragraph.part.relate_to(
        url, "http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink", is_external=True
    )
    link = OxmlElement("w:hyperlink")
    link.set(qn("r:id"), relationship)
    run = paragraph.add_run(text)
    run.font.underline = True
    run.font.color.rgb = RGBColor(0x05, 0x63, 0xC1)
    link.append(run._r)
    paragraph._p.append(link)


def write_docx():
    document = Document()
    # A narrow page, so the text reads at the size of the column it is shown in.
    section = document.sections[0]
    section.page_width = Inches(5.5)
    section.left_margin = section.right_margin = Inches(0.6)
    document.add_heading("Team Offsite Plan", level=1)

    intro = document.add_paragraph("We meet in ")
    intro.add_run("Busan").bold = True
    intro.add_run(" from ")
    intro.add_run("May 12 to 14").italic = True
    intro.add_run(". Book your seat through the ")
    hyperlink(intro, "travel page", "https://example.com/travel")
    intro.add_run(" by April 30.")

    document.add_heading("Agenda", level=2)
    document.add_paragraph("Arrival and check-in", style="List Number")
    document.add_paragraph("Planning sessions", style="List Number")
    document.add_paragraph("Roadmap for the second half", style="List Number 2")
    document.add_paragraph("Hiring plan", style="List Number 2")
    document.add_paragraph("Dinner by the harbor", style="List Number")

    document.add_heading("Budget", level=2)
    table = document.add_table(rows=2 + len(BUDGET), cols=4)
    table.style = "Table Grid"
    header, years = table.rows[0].cells, table.rows[1].cells
    header[0].text = "Item"
    merge_down(header[0]).set(qn("w:val"), "restart")
    merge_down(years[0])
    header[1].merge(header[2]).text = "Per person (USD)"
    years[1].text = "Low"
    years[2].text = "High"
    header[3].text = "Notes"
    merge_down(header[3]).set(qn("w:val"), "restart")
    merge_down(years[3])
    for row in table.rows[:2]:
        for cell in row.cells:
            for run in cell.paragraphs[0].runs:
                run.bold = True
    for row, values in zip(table.rows[2:], BUDGET):
        for cell, value in zip(row.cells, values):
            cell.text = value
        for cell in row.cells[1:3]:
            cell.paragraphs[0].alignment = WD_ALIGN_PARAGRAPH.RIGHT

    # Word's template spaces the nested list and the quote unlike the rest.
    for name in ("List Number", "List Number 2"):
        document.styles[name].paragraph_format.space_before = Pt(0)
        document.styles[name].paragraph_format.space_after = Pt(0)
    quote = document.add_paragraph("Bring a laptop and a warm jacket.", style="Quote")
    quote.paragraph_format.space_before = Pt(12)

    # Fixed dates, in the document and on every zip entry, keep the file the
    # same from one run to the next.
    fixed = datetime.datetime(2026, 1, 1)
    document.core_properties.created = fixed
    document.core_properties.modified = fixed
    document.core_properties.last_modified_by = ""
    document.save(DOCX)
    with zipfile.ZipFile(DOCX) as saved:
        parts = [(entry.filename, saved.read(entry)) for entry in saved.infolist()]
    with zipfile.ZipFile(DOCX, "w") as package:
        for name, data in parts:
            entry = zipfile.ZipInfo(name, date_time=fixed.timetuple()[:6])
            entry.compress_type = zipfile.ZIP_DEFLATED
            package.writestr(entry, data)


THEMES = {
    "light": {
        "canvas": "#ffffff",
        "header": "#f6f8fa",
        "text": "#1f2328",
        "muted": "#59636e",
        "border": "#d1d9e0",
        "row": "#f6f8fa",
        "code": "#818b981f",
        "link": "#0969da",
    },
    "dark": {
        "canvas": "#0d1117",
        "header": "#151b23",
        "text": "#f0f6fc",
        "muted": "#9198a1",
        "border": "#3d444d",
        "row": "#151b23",
        "code": "#656c7633",
        "link": "#4493f8",
    },
}

STYLE = """
* { box-sizing: border-box; }
body { margin: 0; background: transparent; }
.card { width: 1040px; display: grid; grid-template-columns: 1fr 1fr;
  border: 1px solid var(--border); border-radius: 6px; overflow: hidden;
  background: var(--canvas); color: var(--text);
  font: 14px/1.5 -apple-system, BlinkMacSystemFont, "Segoe UI", "Noto Sans", Helvetica, Arial, sans-serif; }
.label { padding: 8px 16px; background: var(--header); border-bottom: 1px solid var(--border);
  text-align: center; font-weight: 600; }
.label code { font: 13px ui-monospace, SFMono-Regular, "SF Mono", Menlo, Consolas, "Liberation Mono", monospace;
  padding: 2px 6px; border-radius: 6px; background: var(--code); }
.cell { padding: 16px; }
.cell + .cell, .label + .label { border-left: 1px solid var(--border); }
.page { display: block; width: 100%; border: 1px solid var(--border); }
.md > :first-child { margin-top: 0; }
.md > :last-child { margin-bottom: 0; }
.md h1, .md h2, .md h3 { margin: 20px 0 12px; font-weight: 600; line-height: 1.25;
  padding-bottom: 0.3em; border-bottom: 1px solid var(--border); }
.md h1 { font-size: 2em; }
.md h2 { font-size: 1.5em; }
.md p, .md ol, .md ul, .md table { margin: 0 0 12px; }
.md ol, .md ul { padding-left: 2em; }
.md li > ol, .md li > ul { margin: 0; }
.md li + li { margin-top: 0.25em; }
.md a { color: var(--link); text-decoration: underline; text-underline-offset: 0.2rem; }
.md blockquote { margin: 0 0 12px; padding: 0 1em; color: var(--muted); border-left: 0.25em solid var(--border); }
.md table { border-collapse: collapse; }
.md th, .md td { padding: 4px 10px; border: 1px solid var(--border); }
.md th { font-weight: 600; text-align: left; }
.md tbody tr:nth-child(2n) { background: var(--row); }
"""


def page_picture(folder):
    stem = folder / "page"
    subprocess.run(
        ["soffice", "--headless", "--convert-to", "pdf", "--outdir", str(folder), str(DOCX)],
        check=True,
        capture_output=True,
    )
    pdf = folder / DOCX.with_suffix(".pdf").name
    subprocess.run(["pdftoppm", "-png", "-r", "144", "-f", "1", "-l", "1", "-singlefile", str(pdf), str(stem)], check=True)
    picture = stem.with_suffix(".png")
    # Cut the page margins down so the text reads at the size of a column.
    subprocess.run(
        ["convert", str(picture), "-trim", "+repage", "-bordercolor", "white", "-border", "36", str(picture)],
        check=True,
    )
    return base64.b64encode(picture.read_bytes()).decode()


def render(folder, theme, page, markdown):
    colors = "".join(f"--{name}: {value}; " for name, value in THEMES[theme].items())
    rendered = MarkdownIt("gfm-like", {"html": True, "linkify": False, "typographer": False}).render(markdown)
    document = f"""<!doctype html><meta charset="utf-8"><style>{STYLE}</style>
<div class="card" style="{colors}">
<div class="label"><code>{html.escape(DOCX.name)}</code></div>
<div class="label"><code>{html.escape(MARKDOWN.name)}</code></div>
<div class="cell"><img class="page" src="data:image/png;base64,{page}"></div>
<div class="cell md">{rendered}</div>
</div>"""
    source = folder / f"{theme}.html"
    source.write_text(document)
    shot = folder / f"{theme}.png"
    subprocess.run(
        [
            os.environ.get("CHROME", "chromium"),
            "--headless",
            "--no-sandbox",
            "--hide-scrollbars",
            "--force-device-scale-factor=2",
            "--default-background-color=00000000",
            "--window-size=1042,2000",
            f"--screenshot={shot}",
            source.as_uri(),
        ],
        check=True,
        capture_output=True,
    )
    target = ASSETS / f"showcase-{theme}.png"
    subprocess.run(["convert", str(shot), "-trim", "+repage", "-strip", str(target)], check=True)


def main():
    write_docx()
    markdown = subprocess.run(
        ["cargo", "run", "--quiet", "--release", "--example", "to_markdown", "--", str(DOCX)],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    MARKDOWN.write_text(markdown)
    with tempfile.TemporaryDirectory() as temporary:
        folder = pathlib.Path(temporary)
        page = page_picture(folder)
        for theme in THEMES:
            render(folder, theme, page, markdown)


if __name__ == "__main__":
    main()
