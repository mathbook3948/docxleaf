import html
import io
import random
import re
import struct
import sys
import zlib
from dataclasses import dataclass, field
from html.parser import HTMLParser
from pathlib import Path
from typing import Callable

SEED = 20240608
FILLER = (
    "river stone lantern copper meadow signal harbor velvet orchard timber "
    "compass ember willow granite thistle margin vessel quartz anchor bramble"
).split()

W = "http://schemas.openxmlformats.org/wordprocessingml/2006/main"
R = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
NAMESPACES = (
    f'xmlns:w="{W}" xmlns:r="{R}" '
    'xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" '
    'xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" '
    'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" '
    'xmlns:wps="http://schemas.microsoft.com/office/word/2010/wordprocessingShape" '
    'xmlns:v="urn:schemas-microsoft-com:vml"'
)
AUTHOR = 'w:author="Reviewer" w:date="2024-01-01T00:00:00Z"'


def unescaped(markdown):
    return re.sub(r"\\(.)", r"\1", markdown)


def flat(markdown):
    text = html.unescape(unescaped(markdown)).replace("*", "")
    return re.sub(r"\s+", " ", text).strip()


def plain(markdown):
    text = re.sub(r"</?[a-zA-Z][^>]*>", "", markdown)
    return flat(text).replace("_", "")


def contains(text):
    return lambda markdown: flat(text) in flat(markdown)


def absent(text):
    return lambda markdown: flat(text) not in flat(markdown)


def heading(level, text):
    atx = re.compile(rf"^ {{0,3}}#{{{level}}}(?!#)[ \t]+(.*?)(?:[ \t]+#+)?[ \t]*$")
    underline = re.compile(r"^ {0,3}=+[ \t]*$" if level == 1 else r"^ {0,3}-+[ \t]*$")
    tag = re.compile(rf"<h{level}[^>]*>(.*?)</h{level}>", re.S)

    def check(markdown):
        lines = markdown.splitlines()
        for index, line in enumerate(lines):
            match = atx.match(line)
            if match and plain(match.group(1)) == text:
                return True
            follows = index + 1 < len(lines) and underline.match(lines[index + 1])
            if level <= 2 and follows and plain(line) == text:
                return True
        return any(plain(found) == text for found in tag.findall(markdown))

    return check


def emphasis(text, bold):
    body = re.escape(flat(text)).replace(r"\ ", r"\s+")
    if bold:
        marks = r"(?:\*{2,3}|_{2,3})"
        tags = rf"<(strong|b)>\s*{body}\s*</\1>"
        pattern = rf"{marks}\s*{body}\s*{marks}|{tags}"
    else:
        star = r"(?<!\*)(?:\*|\*\*\*)"
        star_end = r"(?:\*|\*\*\*)(?!\*)"
        under = r"(?<![_\w])(?:_|___)"
        under_end = r"(?:_|___)(?![_\w])"
        tags = rf"<(em|i)>\s*{body}\s*</\1>"
        pattern = rf"{star}\s*{body}\s*{star_end}|{under}\s*{body}\s*{under_end}|{tags}"
    regex = re.compile(pattern)
    return lambda markdown: bool(regex.search(html.unescape(unescaped_keep_stars(markdown))))


def unescaped_keep_stars(markdown):
    return re.sub(r"\\([^*_])", r"\1", markdown)


def bold(text):
    return emphasis(text, True)


def italic(text):
    return emphasis(text, False)


LIST_LINE = re.compile(
    r"^(?P<indent>[ \t]*)(?:(?P<bullet>[-*+])|(?P<number>\d+)[.)])[ \t]+(?P<text>.*)$"
)


def list_items(markdown):
    items = []
    for line in markdown.splitlines():
        match = LIST_LINE.match(line)
        if match:
            indent = len(match.group("indent").expandtabs(4))
            number = match.group("number")
            items.append((indent, None if number is None else int(number), plain(match.group("text"))))
    return items


def item(items, text):
    return next((found for found in items if found[2] == text), None)


def bullets(*chain):
    def check(markdown):
        items = list_items(markdown)
        found = [item(items, text) for text in chain]
        if any(entry is None or entry[1] is not None for entry in found):
            return False
        return all(parent[0] < child[0] for parent, child in zip(found, found[1:]))

    return check


def same_level(first, second):
    def check(markdown):
        items = list_items(markdown)
        a, b = item(items, first), item(items, second)
        return a is not None and b is not None and a[0] == b[0]

    return check


def numbered(text, number, under=None):
    def check(markdown):
        items = list_items(markdown)
        found = item(items, text)
        if found is None or found[1] != number:
            return False
        if under is None:
            return True
        parent = item(items, under)
        return parent is not None and parent[0] < found[0]

    return check


class TableParser(HTMLParser):
    def __init__(self):
        super().__init__()
        self.tables = []
        self.rows = None
        self.row = None
        self.cell = None
        self.spans = (1, 1)

    def handle_starttag(self, tag, attributes):
        attributes = dict(attributes)
        if tag == "table":
            self.rows = []
        elif tag == "tr" and self.rows is not None:
            self.row = []
        elif tag in ("td", "th") and self.row is not None:
            self.cell = []
            self.spans = (
                int(attributes.get("rowspan") or 1),
                int(attributes.get("colspan") or 1),
            )
        elif tag == "br" and self.cell is not None:
            self.cell.append(" ")

    def handle_data(self, data):
        if self.cell is not None:
            self.cell.append(data)

    def handle_endtag(self, tag):
        if tag in ("td", "th") and self.cell is not None:
            self.row.append((plain("".join(self.cell)), *self.spans))
            self.cell = None
        elif tag == "tr" and self.row is not None:
            self.rows.append(self.row)
            self.row = None
        elif tag == "table" and self.rows is not None:
            self.tables.append(expand(self.rows))
            self.rows = None


def expand(rows):
    grid = {}
    for row_index, row in enumerate(rows):
        column = 0
        for text, rowspan, colspan in row:
            while (row_index, column) in grid:
                column += 1
            for r in range(rowspan):
                for c in range(colspan):
                    grid[(row_index + r, column + c)] = text
            column += colspan
    return grid


SEPARATOR = re.compile(r"^\s*\|?\s*:?-+:?\s*(\|\s*:?-+:?\s*)*\|?\s*$")


def split_row(line):
    line = line.strip()
    if line.startswith("|"):
        line = line[1:]
    if line.endswith("|") and not line.endswith("\\|"):
        line = line[:-1]
    return [plain(cell) for cell in re.split(r"(?<!\\)\|", line)]


def pipe_tables(markdown):
    lines = markdown.splitlines()
    tables = []
    index = 0
    while index + 1 < len(lines):
        if "|" in lines[index] and "|" in lines[index + 1] and SEPARATOR.match(lines[index + 1]):
            rows = [split_row(lines[index])]
            index += 2
            while index < len(lines) and "|" in lines[index] and lines[index].strip():
                rows.append(split_row(lines[index]))
                index += 1
            tables.append(
                {(r, c): text for r, row in enumerate(rows) for c, text in enumerate(row)}
            )
        else:
            index += 1
    return tables


def all_tables(markdown):
    parser = TableParser()
    parser.feed(markdown)
    return pipe_tables(markdown) + parser.tables


def table_cells(expected):
    def check(markdown):
        return any(
            all(grid.get(position) == text for position, text in expected.items())
            for grid in all_tables(markdown)
        )

    return check


def link(text, url):
    label = re.escape(text).replace(r"\ ", r"\s+")
    target = re.escape(url)
    inline = re.compile(
        rf"\[\**_*{label}_*\**\]\(\s*<?{target}>?(?:\s+(?:\"[^\"]*\"|'[^']*'|\([^)]*\)))?\s*\)"
    )
    reference = re.compile(rf"\[\**_*{label}_*\**\]\s*\[([^\]]*)\]")
    short = re.compile(rf"\[\**_*{label}_*\**\](?![\[(])")
    tag = re.compile(rf"<a\s[^>]*href=[\"']{target}[\"'][^>]*>\s*{label}\s*</a>")

    def check(markdown):
        body = unescaped(markdown)
        if inline.search(body) or tag.search(body):
            return True
        labels = [match.group(1) or text for match in reference.finditer(body)]
        if short.search(body):
            labels.append(text)
        for name in labels:
            definition = re.compile(
                rf"^\s{{0,3}}\[{re.escape(name)}\]:\s*<?{target}>?(?:\s+.*)?$", re.I | re.M
            )
            if definition.search(body):
                return True
        return False

    return check


def image(alt):
    pattern = re.escape(alt).replace(r"\ ", r"\s+")
    inline = re.compile(rf"!\[{pattern}\]\s*[(\[]")
    tag = re.compile(rf"<img\s[^>]*alt=[\"']{pattern}[\"']")
    return lambda markdown: bool(inline.search(unescaped(markdown)) or tag.search(markdown))


@dataclass
class Feature:
    name: str
    build: Callable
    checks: list = field(default_factory=list)


def check(label, function):
    return (label, function)


def png(rng, size=8):
    rows = b"".join(
        b"\x00" + bytes(rng.randrange(256) for _ in range(size * 3)) for _ in range(size)
    )

    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 2, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(rows))
        + chunk(b"IEND", b"")
    )


def start(rng, title=None):
    from docx import Document

    document = Document()
    document.add_paragraph(" ".join(rng.choice(FILLER) for _ in range(6)).capitalize() + ".")
    return document


def raw_paragraph(document, inner):
    from docx.oxml import parse_xml

    paragraph = document.add_paragraph()
    for child in list(parse_xml(f"<w:wrap {NAMESPACES}>{inner}</w:wrap>")):
        paragraph._p.append(child)
    return paragraph


def run(text):
    return f'<w:r><w:t xml:space="preserve">{text}</w:t></w:r>'


def add_part(document, name, content_type, relationship, xml):
    from docx.opc.packuri import PackURI
    from docx.opc.part import Part

    part = Part(PackURI(name), content_type, xml.encode(), document.part.package)
    document.part.relate_to(part, relationship)


def add_numbering(document, levels):
    from docx.oxml import parse_xml

    root = document.part.numbering_part.element
    abstract = []
    for index, (fmt, start_value, text) in enumerate(levels):
        entries = "".join(
            f'<w:lvl w:ilvl="{level}"><w:start w:val="{start_value}"/>'
            f'<w:numFmt w:val="{fmt}"/><w:lvlText w:val="{text(level)}"/>'
            f'<w:lvlJc w:val="left"/><w:pPr><w:ind w:left="{720 * (level + 1)}" '
            f'w:hanging="360"/></w:pPr></w:lvl>'
            for level in range(3)
        )
        abstract.append(
            parse_xml(
                f'<w:abstractNum xmlns:w="{W}" w:abstractNumId="{90 + index}">'
                f'<w:multiLevelType w:val="multilevel"/>{entries}</w:abstractNum>'
            )
        )
    first_num = root.find(f"{{{W}}}num")
    for element in abstract:
        first_num.addprevious(element)
    for index in range(len(levels)):
        root.append(
            parse_xml(
                f'<w:num xmlns:w="{W}" w:numId="{90 + index}">'
                f'<w:abstractNumId w:val="{90 + index}"/></w:num>'
            )
        )


def numbered_paragraph(document, text, num_id, level):
    paragraph = document.add_paragraph(text, style="List Paragraph")
    properties = paragraph._p.get_or_add_pPr()
    numbering = properties.get_or_add_numPr()
    numbering.get_or_add_ilvl().val = level
    numbering.get_or_add_numId().val = num_id
    return paragraph


def build_headings(rng):
    document = start(rng)
    for level in range(1, 7):
        document.add_heading(HEADINGS[level - 1], level=level)
        document.add_paragraph(" ".join(rng.choice(FILLER) for _ in range(5)).capitalize() + ".")
    return document


HEADINGS = [
    "Quokka overview",
    "Narwhal background",
    "Axolotl method",
    "Pangolin results",
    "Okapi discussion",
    "Capybara appendix",
]


def build_emphasis(rng):
    document = start(rng)
    paragraph = document.add_paragraph("Before ")
    paragraph.add_run("Zebra stripes").bold = True
    paragraph.add_run(" middle ")
    paragraph.add_run("Lemur tails").italic = True
    paragraph.add_run(" after.")
    return document


def build_bullets(rng):
    document = start(rng)
    add_numbering(document, [("bullet", 1, lambda level: "•")])
    for text, level in [
        ("Fruit", 0),
        ("Apple", 1),
        ("Green apple", 2),
        ("Vegetable", 0),
    ]:
        numbered_paragraph(document, text, 90, level)
    return document


def build_numbers(rng):
    document = start(rng)
    add_numbering(document, [("decimal", 1, lambda level: f"%{level + 1}.")])
    for text, level in [
        ("Alpha", 0),
        ("Alpha one", 1),
        ("Alpha two", 1),
        ("Beta", 0),
        ("Gamma", 0),
    ]:
        numbered_paragraph(document, text, 90, level)
    return document


def build_start_value(rng):
    document = start(rng)
    add_numbering(document, [("decimal", 4, lambda level: f"%{level + 1}.")])
    for text in ["Fourth item", "Fifth item", "Sixth item"]:
        numbered_paragraph(document, text, 90, 0)
    return document


def build_simple_table(rng):
    document = start(rng)
    table = document.add_table(rows=3, cols=3)
    table.style = "Table Grid"
    for r, row in enumerate(SIMPLE_TABLE):
        for c, text in enumerate(row):
            table.cell(r, c).text = text
    return document


SIMPLE_TABLE = [
    ["Fruit", "Count", "Price"],
    ["Mango", "3", "1.20"],
    ["Papaya", "5", "2.40"],
]


def build_merged_table(rng):
    document = start(rng)
    table = document.add_table(rows=4, cols=3)
    table.style = "Table Grid"
    for r in range(4):
        for c in range(3):
            table.cell(r, c).text = f"R{r}C{c}"
    table.cell(0, 0).merge(table.cell(0, 1)).text = "Wide"
    table.cell(2, 0).merge(table.cell(3, 0)).text = "Tall"
    return document


MERGED_CELLS = {
    (0, 0): "Wide",
    (0, 2): "R0C2",
    (1, 0): "R1C0",
    (1, 1): "R1C1",
    (1, 2): "R1C2",
    (2, 0): "Tall",
    (2, 1): "R2C1",
    (2, 2): "R2C2",
    (3, 1): "R3C1",
    (3, 2): "R3C2",
}

LINKS = [
    ("Gecko handbook", "https://example.org/spec/index.html"),
    ("Heron index", "https://example.net/a-b/c?d=1"),
]


def build_links(rng):
    from docx.opc.constants import RELATIONSHIP_TYPE

    document = start(rng)
    inner = run("See the ")
    for index, (text, url) in enumerate(LINKS):
        rid = document.part.relate_to(url, RELATIONSHIP_TYPE.HYPERLINK, is_external=True)
        inner += f'<w:hyperlink r:id="{rid}">{run(text)}</w:hyperlink>'
        inner += run(" and the " if index == 0 else ".")
    raw_paragraph(document, inner)
    return document


NOTES = (
    f'<w:{{kind}}s xmlns:w="{W}" xmlns:r="{R}">'
    '<w:{kind} w:type="separator" w:id="-1"><w:p><w:r><w:separator/></w:r></w:p></w:{kind}>'
    '<w:{kind} w:type="continuationSeparator" w:id="0"><w:p><w:r><w:continuationSeparator/>'
    "</w:r></w:p></w:{kind}>"
    '<w:{kind} w:id="1"><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:{kind}></w:{kind}s>'
)


def build_notes(kind, rng):
    from docx.opc.constants import RELATIONSHIP_TYPE

    document = start(rng)
    text = "Ibis note text" if kind == "footnote" else "Kiwi note text"
    xml = NOTES.replace("{kind}", kind).replace("{text}", text)
    relationship = (
        RELATIONSHIP_TYPE.FOOTNOTES if kind == "footnote" else RELATIONSHIP_TYPE.ENDNOTES
    )
    add_part(
        document,
        f"/word/{kind}s.xml",
        f"application/vnd.openxmlformats-officedocument.wordprocessingml.{kind}s+xml",
        relationship,
        xml,
    )
    reference = (
        f'<w:r><w:rPr><w:vertAlign w:val="superscript"/></w:rPr><w:{kind}Reference w:id="1"/></w:r>'
    )
    raw_paragraph(document, run("Body sentence with a note") + reference + run(" and its end."))
    return document


def build_header(rng):
    document = start(rng)
    header = document.sections[0].header
    header.is_linked_to_previous = False
    header.paragraphs[0].text = "Jaguar running header"
    return document


def build_footer(rng):
    document = start(rng)
    footer = document.sections[0].footer
    footer.is_linked_to_previous = False
    footer.paragraphs[0].text = "Osprey running footer"
    return document


def build_comments(rng):
    document = start(rng)
    paragraph = document.add_paragraph()
    runs = [paragraph.add_run("Commented phrase here")]
    document.add_comment(runs=runs, text="Walrus comment text", author="Reviewer", initials="R")
    return document


def build_image(rng):
    from docx.shared import Inches

    document = start(rng)
    document.add_picture(io.BytesIO(png(rng)), width=Inches(1))
    document.inline_shapes[0]._inline.docPr.set("descr", "Tapir photo description")
    return document


TEXT_BOX = (
    "<w:r><mc:AlternateContent><mc:Choice Requires=\"wps\"><w:drawing>"
    '<wp:anchor distT="0" distB="0" distL="114300" distR="114300" simplePos="0" '
    'relativeHeight="251659264" behindDoc="0" locked="0" layoutInCell="1" allowOverlap="1">'
    '<wp:simplePos x="0" y="0"/><wp:positionH relativeFrom="column"><wp:posOffset>0</wp:posOffset>'
    '</wp:positionH><wp:positionV relativeFrom="paragraph"><wp:posOffset>0</wp:posOffset>'
    '</wp:positionV><wp:extent cx="1800000" cy="600000"/><wp:wrapSquare wrapText="bothSides"/>'
    '<wp:docPr id="20" name="Text Box 1"/><wp:cNvGraphicFramePr/><a:graphic>'
    '<a:graphicData uri="http://schemas.microsoft.com/office/word/2010/wordprocessingShape">'
    '<wps:wsp><wps:cNvSpPr txBox="1"/><wps:spPr><a:xfrm><a:off x="0" y="0"/>'
    '<a:ext cx="1800000" cy="600000"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom>'
    "</wps:spPr><wps:txbx><w:txbxContent><w:p><w:r><w:t>Badger text box words</w:t></w:r></w:p>"
    "</w:txbxContent></wps:txbx><wps:bodyPr/></wps:wsp></a:graphicData></a:graphic></wp:anchor>"
    "</w:drawing></mc:Choice><mc:Fallback><w:pict>"
    '<v:shape id="TextBox1" type="#_x0000_t202" style="width:141pt;height:47pt">'
    "<v:textbox><w:txbxContent><w:p><w:r><w:t>Badger text box words</w:t></w:r></w:p>"
    "</w:txbxContent></v:textbox></v:shape></w:pict></mc:Fallback></mc:AlternateContent></w:r>"
)


def build_text_box(rng):
    document = start(rng)
    raw_paragraph(document, run("Text before the box. ") + TEXT_BOX + run(" Text after the box."))
    return document


def build_tracked(rng):
    document = start(rng)
    inserted = f'<w:ins w:id="101" {AUTHOR}>{run("Marmot fresh words ")}</w:ins>'
    deleted = (
        f'<w:del w:id="102" {AUTHOR}><w:r><w:delText xml:space="preserve">'
        "Stoat stale words </w:delText></w:r></w:del>"
    )
    raw_paragraph(document, run("Kept start. ") + deleted + inserted + run("Kept end."))
    return document


def build_field(rng):
    document = start(rng)
    complex_field = (
        '<w:r><w:fldChar w:fldCharType="begin"/></w:r>'
        '<w:r><w:instrText xml:space="preserve"> PAGE \\* MERGEFORMAT </w:instrText></w:r>'
        '<w:r><w:fldChar w:fldCharType="separate"/></w:r>'
        "<w:r><w:t>1</w:t></w:r>"
        '<w:r><w:fldChar w:fldCharType="end"/></w:r>'
    )
    simple_field = '<w:fldSimple w:instr=" NUMPAGES "><w:r><w:t>1</w:t></w:r></w:fldSimple>'
    raw_paragraph(
        document,
        run("Currently on page ") + complex_field + run(" of ") + simple_field + run(" total."),
    )
    return document


FEATURES = [
    Feature(
        "headings 1 to 6",
        build_headings,
        [check(f"level {n} is a heading", heading(n, HEADINGS[n - 1])) for n in range(1, 7)],
    ),
    Feature(
        "bold",
        build_emphasis,
        [check("phrase is bold", bold("Zebra stripes")), check("text kept", contains("Before"))],
    ),
    Feature(
        "italic",
        build_emphasis,
        [check("phrase is italic", italic("Lemur tails")), check("text kept", contains("after."))],
    ),
    Feature(
        "nested bullets",
        build_bullets,
        [
            check("child is nested under parent", bullets("Fruit", "Apple", "Green apple")),
            check("sibling returns to the top level", same_level("Fruit", "Vegetable")),
        ],
    ),
    Feature(
        "nested numbers",
        build_numbers,
        [
            check("top level counts 1, 2, 3", lambda m: all(
                numbered(text, number)(m)
                for text, number in [("Alpha", 1), ("Beta", 2), ("Gamma", 3)]
            )),
            check("nested level restarts at 1", numbered("Alpha one", 1, under="Alpha")),
            check("nested level counts 2", numbered("Alpha two", 2, under="Alpha")),
        ],
    ),
    Feature(
        "numbered list start",
        build_start_value,
        [
            check("first number is 4", numbered("Fourth item", 4)),
            check("then 5", numbered("Fifth item", 5)),
            check("then 6", numbered("Sixth item", 6)),
        ],
    ),
    Feature(
        "simple table",
        build_simple_table,
        [
            check(
                "cells sit in their rows and columns",
                table_cells({(r, c): text for r, row in enumerate(SIMPLE_TABLE) for c, text in enumerate(row)}),
            )
        ],
    ),
    Feature(
        "merged cells",
        build_merged_table,
        [
            check("other cells keep their grid columns", table_cells(MERGED_CELLS)),
            check("merged text is kept", lambda m: contains("Wide")(m) and contains("Tall")(m)),
        ],
    ),
    Feature(
        "hyperlinks",
        build_links,
        [check(f"{text} links to its URL", link(text, url)) for text, url in LINKS],
    ),
    Feature(
        "footnotes",
        lambda rng: build_notes("footnote", rng),
        [
            check("footnote text is present", contains("Ibis note text")),
            check("body text is present", contains("Body sentence with a note")),
        ],
    ),
    Feature(
        "endnotes",
        lambda rng: build_notes("endnote", rng),
        [
            check("endnote text is present", contains("Kiwi note text")),
            check("body text is present", contains("Body sentence with a note")),
        ],
    ),
    Feature("header", build_header, [check("header text is present", contains("Jaguar running header"))]),
    Feature("footer", build_footer, [check("footer text is present", contains("Osprey running footer"))]),
    Feature(
        "comments",
        build_comments,
        [
            check("comment text is present", contains("Walrus comment text")),
            check("commented text is present", contains("Commented phrase here")),
        ],
    ),
    Feature("image alt text", build_image, [check("image carries its alt text", image("Tapir photo description"))]),
    Feature(
        "text boxes",
        build_text_box,
        [
            check("text box words are present", contains("Badger text box words")),
            check("surrounding text is present", lambda m: contains("Text before the box.")(m) and contains("Text after the box.")(m)),
        ],
    ),
    Feature(
        "tracked insertions",
        build_tracked,
        [
            check("inserted text is present", contains("Marmot fresh words")),
            check("unchanged text is present", lambda m: contains("Kept start.")(m) and contains("Kept end.")(m)),
        ],
    ),
    Feature(
        "tracked deletions",
        build_tracked,
        [check("deleted text is absent", absent("Stoat stale words"))],
    ),
    Feature(
        "fields",
        build_field,
        [
            check("field results are kept", contains("Currently on page 1 of 1 total.")),
            check("field instructions do not leak", lambda m: absent("MERGEFORMAT")(m) and absent("NUMPAGES")(m)),
        ],
    ),
]


def slug(name):
    return re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")


def generate(target):
    from fixtures import save

    target.mkdir(parents=True, exist_ok=True)
    for index, feature in enumerate(FEATURES):
        rng = random.Random(SEED + index)
        save(feature.build(rng), target / f"{slug(feature.name)}.docx")


def score(markdown_by_feature):
    results = {}
    for feature in FEATURES:
        markdown = markdown_by_feature[feature.name]
        results[feature.name] = [
            (label, bool(function(markdown))) for label, function in feature.checks
        ]
    return results


SENTENCE = "Before {} middle {} after."

ACCEPTED = {
    "headings 1 to 6": [
        "\n".join(f"{'#' * n} {HEADINGS[n - 1]}" for n in range(1, 7)),
        "\n".join(
            [f"{HEADINGS[0]}\n===", f"{HEADINGS[1]}\n---"]
            + [f"{'#' * n} **{HEADINGS[n - 1]}** #" for n in range(3, 7)]
        ),
    ],
    "bold": [
        SENTENCE.format(*pair)
        for pair in [
            ("**Zebra stripes**", "Lemur tails"),
            ("__Zebra stripes__", "Lemur tails"),
            ("<strong>Zebra stripes</strong>", "Lemur tails"),
            ("***Zebra stripes***", "Lemur tails"),
        ]
    ],
    "italic": [
        SENTENCE.format(*pair)
        for pair in [
            ("Zebra stripes", "*Lemur tails*"),
            ("Zebra stripes", "_Lemur tails_"),
            ("Zebra stripes", "***Lemur tails***"),
            ("Zebra stripes", "<em>Lemur tails</em>"),
        ]
    ],
    "nested bullets": [
        "- Fruit\n  - Apple\n    - Green apple\n- Vegetable",
        "* Fruit\n\t* Apple\n\t\t* Green apple\n* Vegetable",
    ],
    "nested numbers": [
        "1. Alpha\n    1. Alpha one\n    2. Alpha two\n2. Beta\n3. Gamma",
        "1) Alpha\n\t1) Alpha one\n\t2) Alpha two\n2) Beta\n3) Gamma",
    ],
    "simple table": [
        "| Fruit | Count | Price |\n| --- | --- | --- |\n| Mango | 3 | 1.20 |\n| Papaya | 5 | 2.40 |",
        "Fruit | Count | Price\n:-- | --: | ---\nMango | 3 | 1.20\nPapaya | 5 | 2.40",
        "<table><tr><th>Fruit</th><th>Count</th><th>Price</th></tr>"
        "<tr><td>Mango</td><td>3</td><td>1.20</td></tr>"
        "<tr><td>Papaya</td><td>5</td><td>2.40</td></tr></table>",
    ],
    "merged cells": [
        "| Wide | Wide | R0C2 |\n| - | - | - |\n| R1C0 | R1C1 | R1C2 |\n"
        "| Tall | R2C1 | R2C2 |\n| | R3C1 | R3C2 |",
        '<table><tr><td colspan="2">Wide</td><td>R0C2</td></tr>'
        "<tr><td>R1C0</td><td>R1C1</td><td>R1C2</td></tr>"
        '<tr><td rowspan="2">Tall</td><td>R2C1</td><td>R2C2</td></tr>'
        "<tr><td>R3C1</td><td>R3C2</td></tr></table>",
    ],
    "hyperlinks": [
        '[Gecko handbook](https://example.org/spec/index.html) '
        '[Heron index](<https://example.net/a-b/c?d=1> "title")',
        "[Gecko handbook][1] [Heron index]\n\n[1]: https://example.org/spec/index.html\n"
        "[heron index]: https://example.net/a-b/c?d=1",
        '<a href="https://example.org/spec/index.html">Gecko handbook</a> '
        '<a href="https://example.net/a-b/c?d=1">Heron index</a>',
    ],
    "image alt text": [
        "![Tapir photo description](media/image1.png)",
        '<img src="x" alt="Tapir photo description">',
    ],
}

REJECTED = {
    "headings 1 to 6": ["\n".join(f"## {text}" for text in HEADINGS)],
    "bold": [SENTENCE.format("Zebra stripes", "Lemur tails"), SENTENCE.format("*Zebra stripes*", "x")],
    "italic": [SENTENCE.format("x", "Lemur tails"), SENTENCE.format("x", "**Lemur tails**")],
    "nested bullets": ["- Fruit\n- Apple\n- Green apple\n- Vegetable"],
    "nested numbers": ["1. Alpha\n1. Alpha one\n2. Alpha two\n2. Beta\n3. Gamma"],
    "simple table": ["Fruit\tCount\tPrice\nMango\t3\t1.20\nPapaya\t5\t2.40"],
    "merged cells": [
        "| Wide | R0C2 |\n| - | - |\n| R1C0 | R1C1 | R1C2 |\n| Tall | R2C1 | R2C2 |\n| R3C1 | R3C2 |"
    ],
    "hyperlinks": ["Gecko handbook https://example.org/spec/index.html Heron index"],
    "image alt text": ["![](media/image1.png) Tapir photo description"],
    "tracked deletions": ["Kept start. Stoat stale words Kept end."],
}


def passes(feature, markdown):
    return all(function(markdown) for _, function in feature.checks)


def selftest():
    by_name = {feature.name: feature for feature in FEATURES}
    problems = []
    for name, samples in ACCEPTED.items():
        for sample in samples:
            if not passes(by_name[name], sample):
                problems.append(f"{name}: valid rendering rejected: {sample[:60]!r}")
    for name, samples in REJECTED.items():
        for sample in samples:
            if passes(by_name[name], sample):
                problems.append(f"{name}: wrong rendering accepted: {sample[:60]!r}")
    return problems


def main(arguments):
    if arguments[:1] == ["generate"] and len(arguments) == 2:
        generate(Path(arguments[1]))
        return 0
    if arguments == ["selftest"]:
        problems = selftest()
        print("\n".join(problems) or "selftest ok")
        return 1 if problems else 0
    print("usage: quality.py generate <directory> | selftest", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
