import random
import datetime
import sys
import zipfile
from pathlib import Path

from docx import Document

SEED = 20240607
FIXED_TIME = datetime.datetime(2024, 1, 1)
FIXED_ZIP_TIME = (2024, 1, 1, 0, 0, 0)
WORDS = (
    "river stone lantern copper meadow signal harbor velvet orchard timber "
    "compass ember willow granite thistle margin vessel quartz anchor bramble "
    "cobalt drift fennel glacier hollow indigo juniper kettle lattice mosaic "
    "nectar opal prairie quiver russet saffron tundra umber vista wicker yarrow zephyr"
).split()


def save(document, path):
    properties = document.core_properties
    properties.created = FIXED_TIME
    properties.modified = FIXED_TIME
    properties.last_printed = FIXED_TIME
    temporary = path.with_suffix(".tmp")
    document.save(temporary)
    with zipfile.ZipFile(temporary) as source, zipfile.ZipFile(
        path, "w", zipfile.ZIP_DEFLATED
    ) as target:
        for item in source.infolist():
            entry = zipfile.ZipInfo(item.filename, FIXED_ZIP_TIME)
            entry.compress_type = zipfile.ZIP_DEFLATED
            target.writestr(entry, source.read(item))
    temporary.unlink()


def sentence(rng, count):
    return " ".join(rng.choice(WORDS) for _ in range(count)).capitalize() + "."


def paragraph_text(rng):
    return " ".join(sentence(rng, rng.randint(8, 16)) for _ in range(rng.randint(3, 6)))


def add_body_paragraph(document, rng):
    paragraph = document.add_paragraph()
    for index in range(rng.randint(3, 6)):
        run = paragraph.add_run(sentence(rng, rng.randint(6, 14)) + " ")
        if index % 3 == 1:
            run.bold = True
        elif index % 3 == 2:
            run.italic = True


def add_table(document, rng, rows, columns):
    table = document.add_table(rows=rows, cols=columns)
    table.style = "Table Grid"
    for row in table.rows:
        for cell in row.cells:
            cell.text = " ".join(rng.choice(WORDS) for _ in range(rng.randint(1, 3)))


def add_list(document, rng, style, items):
    for _ in range(items):
        document.add_paragraph(sentence(rng, rng.randint(4, 10)), style=style)


def report(path):
    rng = random.Random(SEED)
    document = Document()
    document.add_heading("Annual report", level=0)
    for page in range(300):
        if page % 30 == 0:
            document.add_heading(sentence(rng, 3), level=1)
        elif page % 6 == 0:
            document.add_heading(sentence(rng, 4), level=2)
        elif page % 3 == 0:
            document.add_heading(sentence(rng, 4), level=3)
        for _ in range(4):
            add_body_paragraph(document, rng)
        add_list(document, rng, "List Bullet" if page % 2 else "List Number", 4)
        if page % 4 == 0:
            add_table(document, rng, 20, 5)
        document.add_page_break()
    save(document, path)


def tables(path):
    rng = random.Random(SEED + 1)
    document = Document()
    document.add_heading("Tables", level=1)
    for _ in range(200):
        add_table(document, rng, 30, 8)
        document.add_paragraph(sentence(rng, 6))
    save(document, path)


def small(path):
    rng = random.Random(SEED + 2)
    document = Document()
    document.add_heading("Meeting notes", level=1)
    for _ in range(3):
        add_body_paragraph(document, rng)
    add_list(document, rng, "List Bullet", 3)
    add_table(document, rng, 4, 3)
    save(document, path)


def main():
    target = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent / "inputs"
    target.mkdir(parents=True, exist_ok=True)
    report(target / "report.docx")
    tables(target / "tables.docx")
    small(target / "small.docx")


main()
