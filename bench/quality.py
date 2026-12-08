import base64
import io
import random
import re
import struct
import sys
import tempfile
import urllib.parse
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

VOID = {"area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr"}
BLOCKS = {
    "address", "article", "aside", "blockquote", "body", "dd", "details", "div", "dl", "dt",
    "figure", "footer", "h1", "h2", "h3", "h4", "h5", "h6", "header", "hr", "li", "main", "nav",
    "ol", "p", "pre", "section", "table", "tbody", "td", "tfoot", "th", "thead", "tr", "ul", "br",
}
CONTAINERS = {"li", "dd", "td", "th", "blockquote", "p", "div", "section"}


def norm(text):
    return re.sub(r"\s+", " ", text.replace(" ", " ")).strip()


class Node:
    def __init__(self, tag, attrs=None, parent=None):
        self.tag = tag
        self.attrs = attrs or {}
        self.parent = parent
        self.children = []

    def walk(self):
        yield self
        for child in self.children:
            if isinstance(child, Node):
                yield from child.walk()

    def find(self, *tags):
        return [node for node in self.walk() if node.tag in tags]

    def ancestors(self):
        node = self.parent
        while node is not None:
            yield node
            node = node.parent

    def within(self, other):
        return any(ancestor is other for ancestor in self.ancestors())

    def flatten(self, separator, skip=()):
        parts = []
        for child in self.children:
            if isinstance(child, str):
                parts.append(child.replace("\n", " "))
            elif child.tag in skip:
                continue
            elif child.tag in BLOCKS:
                parts.append(separator + child.flatten(separator, skip) + separator)
            else:
                parts.append(child.flatten(separator, skip))
        return "".join(parts)

    def text(self, skip=()):
        return norm(self.flatten(" ", skip))


class TreeBuilder(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.root = Node("root")
        self.current = self.root

    def handle_starttag(self, tag, attributes):
        node = Node(tag, {key: value or "" for key, value in attributes}, self.current)
        self.current.children.append(node)
        if tag not in VOID:
            self.current = node

    def handle_startendtag(self, tag, attributes):
        node = Node(tag, {key: value or "" for key, value in attributes}, self.current)
        self.current.children.append(node)

    def handle_endtag(self, tag):
        node = self.current
        while node is not self.root and node.tag != tag:
            node = node.parent
        if node is not self.root:
            self.current = node.parent

    def handle_data(self, data):
        self.current.children.append(data)


_PARSER = None


def markdown_parser():
    global _PARSER
    if _PARSER is None:
        from markdown_it import MarkdownIt
        from mdit_py_plugins.footnote import footnote_plugin

        _PARSER = (
            MarkdownIt("commonmark", {"html": True})
            .enable(["table", "strikethrough"])
            .use(footnote_plugin)
        )
    return _PARSER


class Doc:
    def __init__(self, markdown, base=None, media=None):
        self.markdown = markdown
        self.base = Path(base) if base else None
        builder = TreeBuilder()
        builder.feed(markdown_parser().render(markdown))
        builder.close()
        self.root = builder.root
        self.text = self.root.text()
        self.lines = [
            line
            for line in (norm(part) for part in self.root.flatten("\n").split("\n"))
            if line
        ]
        self.media = [
            path.read_bytes() for path in sorted(Path(media).rglob("*")) if path.is_file()
        ] if media and Path(media).exists() else []

    def find(self, *tags):
        return self.root.find(*tags)

    def identified(self, name):
        return [
            node
            for node in self.root.walk()
            if node.attrs.get("id") == name or (node.tag == "a" and node.attrs.get("name") == name)
        ]

    def resolve(self, source):
        source = urllib.parse.unquote(source.strip())
        if source.startswith("data:"):
            head, _, body = source.partition(",")
            if ";base64" not in head:
                return None
            try:
                return base64.b64decode(body, validate=True)
            except ValueError:
                return None
        if self.base is None or re.match(r"^[a-zA-Z][a-zA-Z0-9+.-]*:", source):
            return None
        path = self.base / source
        return path.read_bytes() if path.is_file() else None


def decode_png(data):
    try:
        if data[:8] != b"\x89PNG\r\n\x1a\n":
            return None
        position, header, packed = 8, None, b""
        while position + 8 <= len(data):
            length, kind = struct.unpack(">I4s", data[position : position + 8])
            body = data[position + 8 : position + 8 + length]
            position += 12 + length
            if kind == b"IHDR":
                header = struct.unpack(">IIBBBBB", body)
            elif kind == b"IDAT":
                packed += body
            elif kind == b"IEND":
                break
        width, height, depth, color, _, _, interlace = header
        if depth != 8 or interlace or color not in (2, 6):
            return None
        step = 3 if color == 2 else 4
        stride = width * step
        raw = zlib.decompress(packed)
        previous = bytearray(stride)
        pixels = bytearray()
        for row in range(height):
            offset = row * (stride + 1)
            kind = raw[offset]
            line = bytearray(raw[offset + 1 : offset + 1 + stride])
            for index in range(stride):
                left = line[index - step] if index >= step else 0
                up = previous[index]
                corner = previous[index - step] if index >= step else 0
                if kind == 1:
                    line[index] = (line[index] + left) & 255
                elif kind == 2:
                    line[index] = (line[index] + up) & 255
                elif kind == 3:
                    line[index] = (line[index] + (left + up) // 2) & 255
                elif kind == 4:
                    estimate = left + up - corner
                    nearest = min(
                        (abs(estimate - left), 0, left),
                        (abs(estimate - up), 1, up),
                        (abs(estimate - corner), 2, corner),
                    )[2]
                    line[index] = (line[index] + nearest) & 255
            previous = line
            for column in range(width):
                pixels += line[column * step : column * step + 3]
        return (width, height, bytes(pixels))
    except (TypeError, ValueError, struct.error, zlib.error, IndexError):
        return None


def same_picture(candidate, expected):
    return candidate is not None and decode_png(candidate) == decode_png(expected)


def contains(text):
    return lambda doc: norm(text) in doc.text


def absent(text):
    return lambda doc: norm(text) not in doc.text


def all_of(*checks):
    return lambda doc: all(function(doc) for function in checks)


def heading(level, text):
    return lambda doc: any(
        node.text() == norm(text) and not any(a.tag == "pre" for a in node.ancestors())
        for node in doc.find(f"h{level}")
    )


def not_heading(text):
    return lambda doc: not any(
        node.text() == norm(text) for node in doc.find("h1", "h2", "h3", "h4", "h5", "h6")
    )


def styled(tags, text, attribute=None):
    def check(doc):
        for node in doc.find(*tags):
            if attribute is not None and not attribute(node):
                continue
            if node.text() == norm(text):
                return True
        return False

    return check


BOLD = ("strong", "b")
ITALIC = ("em", "i")
STRIKE = ("del", "s", "strike")


def bold(text):
    return styled(BOLD, text)


def italic(text):
    return styled(ITALIC, text)


def strike(text):
    return styled(STRIKE, text)


def underline(text):
    def marked(node):
        return node.tag == "u" or "underline" in node.attrs.get("style", "").replace(" ", "")

    return lambda doc: any(
        node.text() == norm(text) and marked(node) for node in doc.find("u", "span")
    )


def small_caps(text):
    def marked(node):
        style = node.attrs.get("style", "").replace(" ", "").lower()
        return "smallcaps" in node.attrs.get("class", "").lower().split() or "small-caps" in style

    return lambda doc: any(
        node.text() == norm(text) and marked(node) for node in doc.find("span")
    )


def superscript(text):
    return styled(("sup",), text)


def subscript(text):
    return styled(("sub",), text)


@dataclass
class Item:
    node: Node
    text: str
    ordered: bool
    number: int
    parent: "Item | None"
    depth: int


def outer_lists(node):
    for child in node.children:
        if isinstance(child, Node):
            if child.tag in ("ul", "ol"):
                yield child
            else:
                yield from outer_lists(child)


def list_items(doc):
    items = []

    def visit(list_node, parent):
        ordered = list_node.tag == "ol"
        try:
            start = int(list_node.attrs.get("start", 1))
        except ValueError:
            start = 1
        index = 0
        for entry in list_node.children:
            if isinstance(entry, Node) and entry.tag == "li":
                item = Item(
                    entry,
                    entry.text(skip=("ul", "ol")),
                    ordered,
                    start + index,
                    parent,
                    0 if parent is None else parent.depth + 1,
                )
                items.append(item)
                for nested in outer_lists(entry):
                    visit(nested, item)
                index += 1

    for top in outer_lists(doc.root):
        visit(top, None)
    return items


def item_named(items, text):
    return next((found for found in items if found.text == norm(text)), None)


def bullets(*chain):
    def check(doc):
        items = list_items(doc)
        found = [item_named(items, text) for text in chain]
        if any(entry is None or entry.ordered for entry in found):
            return False
        return found[0].parent is None and all(
            child.parent is parent for parent, child in zip(found, found[1:])
        )

    return check


def same_level(first, second):
    def check(doc):
        items = list_items(doc)
        a, b = item_named(items, first), item_named(items, second)
        return (
            a is not None
            and b is not None
            and a.depth == b.depth
            and a.parent is b.parent
            and a.node.parent is b.node.parent
        )

    return check


def numbered(text, number, under=None):
    def check(doc):
        items = list_items(doc)
        found = item_named(items, text)
        if found is None or not found.ordered or found.number != number:
            return False
        if under is None:
            return True
        return found.parent is not None and found.parent is item_named(items, under)

    return check


@dataclass
class Cell:
    node: Node
    text: str
    header: bool


@dataclass
class Table:
    node: Node
    grid: dict

    def variants(self):
        yield self.grid
        rows = {row for row, _ in self.grid}
        if len(rows) > 1 and all(
            cell.text == "" for (row, _), cell in self.grid.items() if row == 0
        ):
            yield {(row - 1, column): cell for (row, column), cell in self.grid.items() if row > 0}


def span(value):
    try:
        return max(int(value or 1), 1)
    except ValueError:
        return 1


def tables(doc):
    found = []
    for table in doc.find("table"):
        grid = {}
        rows = [
            row
            for row in table.find("tr")
            if next((a for a in row.ancestors() if a.tag == "table"), None) is table
        ]
        for row_index, row in enumerate(rows):
            column = 0
            for node in row.children:
                if not isinstance(node, Node) or node.tag not in ("td", "th"):
                    continue
                while (row_index, column) in grid:
                    column += 1
                cell = Cell(node, node.text(skip=("table",)), node.tag == "th")
                for r in range(span(node.attrs.get("rowspan"))):
                    for c in range(span(node.attrs.get("colspan"))):
                        grid[(row_index + r, column + c)] = cell
                column += span(node.attrs.get("colspan"))
        found.append(Table(table, grid))
    return found


def grid_matches(grid, expected):
    return all(
        position in grid and grid[position].text == norm(text)
        for position, text in expected.items()
    )


def table_cells(expected):
    return lambda doc: any(
        grid_matches(grid, expected) for table in tables(doc) for grid in table.variants()
    )


def header_cells(expected):
    def check(doc):
        for table in tables(doc):
            for grid in table.variants():
                if grid_matches(grid, expected) and all(grid[position].header for position in expected):
                    return True
        return False

    return check


def nested_table(outer, position, inner):
    def check(doc):
        found = tables(doc)
        for table in found:
            for grid in table.variants():
                if not grid_matches(grid, outer) or position not in grid:
                    continue
                host = grid[position].node
                for candidate in found:
                    if candidate.node is not host and candidate.node.within(host):
                        if any(grid_matches(g, inner) for g in candidate.variants()):
                            return True
        return False

    return check


def link(text, url):
    return lambda doc: any(
        node.attrs.get("href") == url and node.text() == norm(text) for node in doc.find("a")
    )


def container_with(node, text):
    for candidate in [node, *node.ancestors()]:
        if candidate.tag in CONTAINERS and norm(text) in candidate.text():
            return candidate
    return None


def points_to(text):
    def check(doc):
        for reference in doc.find("a"):
            target = reference.attrs.get("href", "")
            if len(target) < 2 or not target.startswith("#"):
                continue
            for node in doc.identified(urllib.parse.unquote(target[1:])):
                holder = container_with(node, text)
                if holder is not None and not reference.within(holder) and reference is not holder:
                    return True
        return False

    return check


def internal_link(text):
    def check(doc):
        return any(
            node.text() == norm(text) and node.attrs.get("href", "").startswith("#")
            and len(node.attrs["href"]) > 1
            for node in doc.find("a")
        )

    return check


def image(alt):
    return lambda doc: any(node.attrs.get("alt") == alt for node in doc.find("img"))


def picture_kept(expected):
    return lambda doc: any(same_picture(data, expected) for data in doc.media) or any(
        same_picture(doc.resolve(node.attrs.get("src", "")), expected) for node in doc.find("img")
    )


def picture_shown(expected):
    return lambda doc: any(
        same_picture(doc.resolve(node.attrs.get("src", "")), expected) for node in doc.find("img")
    )


def separate_lines(first, second):
    def check(doc):
        lines = doc.lines
        a = next((i for i, line in enumerate(lines) if norm(first) in line), None)
        b = next((i for i, line in enumerate(lines) if norm(second) in line), None)
        return a is not None and b is not None and a != b

    return check


def between(before, symbols, after):
    pattern = re.compile(
        rf"{re.escape(norm(before))}\s*[{re.escape(symbols)}]\s*{re.escape(norm(after))}"
    )
    return lambda doc: bool(pattern.search(doc.text))


def cell_list(paragraphs, items):
    def check(doc):
        for cell in doc.find("td", "th"):
            text = cell.text()
            if not all(norm(paragraph) in text for paragraph in paragraphs):
                continue
            for container in cell.find("ul", "ol"):
                entries = [
                    child.text(skip=("ul", "ol"))
                    for child in container.children
                    if isinstance(child, Node) and child.tag == "li"
                ]
                if entries == [norm(item) for item in items]:
                    return True
        return False

    return check


def cell_text(paragraphs):
    return lambda doc: any(
        all(norm(paragraph) in cell.text() for paragraph in paragraphs)
        for cell in doc.find("td", "th")
    )


def highlighted(text):
    def marked(node):
        if node.tag == "mark":
            return True
        classes = node.attrs.get("class", "").lower().split()
        style = node.attrs.get("style", "").lower()
        return (
            any(name == "mark" or "highlight" in name for name in classes)
            or "highlight" in style
            or "background" in style
        )

    return lambda doc: any(
        node.text() == norm(text) and marked(node) for node in doc.find("mark", "span")
    )


DOLLAR_DISPLAY = re.compile(r"\$\$(.+?)\$\$")
DOLLAR_INLINE = re.compile(r"\$([^$]+?)\$")


def math_regions(doc):
    text = doc.root.text(skip=("pre", "code"))
    regions = DOLLAR_DISPLAY.findall(text)
    regions += DOLLAR_INLINE.findall(DOLLAR_DISPLAY.sub(" ", text))
    for node in doc.find("span", "div"):
        if "math" in node.attrs.get("class", "").lower().split():
            regions.append(node.text())
    for node in doc.find("code"):
        siblings = node.parent.children
        position = next(i for i, child in enumerate(siblings) if child is node)
        if node.parent.tag == "pre":
            if "language-math" in node.attrs.get("class", "").split():
                regions.append(node.text())
        elif (
            0 < position < len(siblings) - 1
            and isinstance(siblings[position - 1], str)
            and isinstance(siblings[position + 1], str)
            and siblings[position - 1].endswith("$")
            and siblings[position + 1].startswith("$")
        ):
            regions.append(node.text())
    return regions


def operand(symbol):
    return r"(?:\{\s*" + re.escape(symbol) + r"\s*\}|" + re.escape(symbol) + ")"


def tex_fraction(top, bottom):
    pattern = re.compile(
        r"\\[dtc]?frac\s*" + operand(top) + r"\s*" + operand(bottom)
        + r"|\{?\s*" + operand(top) + r"\s*\\over\s*" + operand(bottom) + r"\s*\}?"
    )
    return pattern


def tex_power(base, exponent):
    return re.compile(operand(base) + r"\s*\^\s*" + operand(exponent))


def mathml_pair(doc, tag, first, second):
    for node in doc.find(tag):
        parts = [child for child in node.children if isinstance(child, Node)]
        if (
            len(parts) == 2
            and parts[0].text() == first
            and parts[1].text() == second
            and any(a.tag == "math" for a in node.ancestors())
        ):
            return True
    return False


def equation_has(pattern, tag, first, second):
    return lambda doc: any(pattern.search(region) for region in math_regions(doc)) or mathml_pair(
        doc, tag, first, second
    )


def equation_symbols(*symbols):
    def check(doc):
        if any(all(symbol in region for symbol in symbols) for region in math_regions(doc)):
            return True
        return any(
            all(symbol in node.text() for symbol in symbols) for node in doc.find("math")
        )

    return check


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




PICTURE = png(random.Random(20240609), 12)


def styled_run(properties, text):
    return f'<w:r><w:rPr>{properties}</w:rPr><w:t xml:space="preserve">{text}</w:t></w:r>'


def build_styled(properties, phrase):
    def build(rng):
        document = start(rng)
        raw_paragraph(
            document, run("Before ") + styled_run(properties, phrase) + run(" after.")
        )
        return document

    return build


def build_picture(rng):
    from docx.shared import Inches

    document = start(rng)
    document.add_picture(io.BytesIO(PICTURE), width=Inches(1))
    document.inline_shapes[0]._inline.docPr.set("descr", "Lynx portrait description")
    return document


NESTED_OUTER = {
    (0, 0): "Outer A",
    (0, 1): "Outer B",
    (1, 0): "Outer C",
    (1, 1): "Outer D",
}
NESTED_PLAIN = {position: text for position, text in NESTED_OUTER.items() if position != (1, 1)}
NESTED_INNER = {
    (0, 0): "Inner 1",
    (0, 1): "Inner 2",
    (1, 0): "Inner 3",
    (1, 1): "Inner 4",
}


def build_nested_table(rng):
    document = start(rng)
    outer = document.add_table(rows=2, cols=2)
    outer.style = "Table Grid"
    for (r, c), text in NESTED_OUTER.items():
        outer.cell(r, c).text = text
    inner = outer.cell(1, 1).add_table(rows=2, cols=2)
    inner.style = "Table Grid"
    for (r, c), text in NESTED_INNER.items():
        inner.cell(r, c).text = text
    return document


HEADER_TABLE = {(0, 0): "Name", (0, 1): "Qty", (1, 0): "Plum", (1, 1): "7", (2, 0): "Fig", (2, 1): "9"}


def build_header_row(rng):
    from docx.oxml import parse_xml

    document = start(rng)
    table = document.add_table(rows=3, cols=2)
    table.style = "Table Grid"
    for (r, c), text in HEADER_TABLE.items():
        table.cell(r, c).text = text
    table.rows[0]._tr.get_or_add_trPr().append(parse_xml(f'<w:tblHeader xmlns:w="{W}"/>'))
    return document


def build_line_break(rng):
    document = start(rng)
    raw_paragraph(
        document, run("Heron first line") + "<w:r><w:br/></w:r>" + run("Heron second line")
    )
    return document


def build_outline(rng):
    from docx.oxml import parse_xml

    document = start(rng)
    paragraph = raw_paragraph(document, run("Marlin chapter title"))
    paragraph._p.get_or_add_pPr().append(parse_xml(f'<w:outlineLvl xmlns:w="{W}" w:val="1"/>'))
    raw_paragraph(document, run("Plain body words follow the chapter."))
    return document


def build_symbols(rng):
    document = start(rng)
    symbol = '<w:r><w:sym w:font="{}" w:char="{}"/></w:r>'
    raw_paragraph(
        document,
        run("Before ")
        + symbol.format("Symbol", "F061")
        + run(" middle ")
        + symbol.format("Wingdings", "F0FC")
        + run(" after."),
    )
    return document


def build_restart(rng):
    from docx.oxml import parse_xml

    document = start(rng)
    add_numbering(document, [("decimal", 1, lambda level: f"%{level + 1}.")])
    document.part.numbering_part.element.append(
        parse_xml(
            f'<w:num xmlns:w="{W}" w:numId="91"><w:abstractNumId w:val="90"/>'
            '<w:lvlOverride w:ilvl="0"><w:startOverride w:val="1"/></w:lvlOverride></w:num>'
        )
    )
    for text, num_id in [("Alpha", 90), ("Beta", 90)]:
        numbered_paragraph(document, text, num_id, 0)
    document.add_paragraph("Between the two lists.")
    for text, num_id in [("Gamma", 91), ("Delta", 91)]:
        numbered_paragraph(document, text, num_id, 0)
    return document


BOOKMARK_LABEL = "Jump to the pangolin target"
BOOKMARK_TEXT = "Pangolin target paragraph"


def build_bookmark_link(rng):
    document = start(rng)
    raw_paragraph(
        document,
        f'<w:hyperlink w:anchor="PangolinMark" w:history="1">{run(BOOKMARK_LABEL)}</w:hyperlink>',
    )
    raw_paragraph(
        document,
        '<w:bookmarkStart w:id="7" w:name="PangolinMark"/>'
        + run(BOOKMARK_TEXT)
        + '<w:bookmarkEnd w:id="7"/>',
    )
    return document


CELL_PARAGRAPHS = ["First paragraph in cell.", "Second paragraph in cell."]
CELL_ITEMS = ["bullet one", "bullet two"]
CELL_TABLE = {(0, 0): "Name", (0, 1): "Notes", (1, 0): "Alpha"}


def build_cell_blocks(rng):
    document = start(rng)
    table = document.add_table(rows=2, cols=2)
    table.style = "Table Grid"
    for (r, c), text in CELL_TABLE.items():
        table.cell(r, c).text = text
    cell = table.cell(1, 1)
    cell.text = CELL_PARAGRAPHS[0]
    cell.add_paragraph(CELL_PARAGRAPHS[1])
    for item in CELL_ITEMS:
        cell.add_paragraph(item, style="List Bullet")
    return document


HIGHLIGHT_PHRASE = "Quokka highlighted phrase"
MATH_NAMESPACE = "http://schemas.openxmlformats.org/officeDocument/2006/math"


def math_run(text):
    return f"<m:r><m:t>{text}</m:t></m:r>"


def build_equation(rng):
    equation = (
        f'<m:oMath xmlns:m="{MATH_NAMESPACE}">'
        + math_run("z=")
        + "<m:f><m:num>" + math_run("p") + "</m:num><m:den>" + math_run("q") + "</m:den></m:f>"
        + math_run("+")
        + "<m:sSup><m:e>" + math_run("x") + "</m:e><m:sup>" + math_run("2") + "</m:sup></m:sSup>"
        + "</m:oMath>"
    )
    document = start(rng)
    raw_paragraph(document, run("The relation ") + equation + run(" holds."))
    return document


@dataclass
class Feature:
    name: str
    build: Callable
    checks: list = field(default_factory=list)
    origin: str = "docxleaf"
    keeps_images: bool = False


def check(label, function):
    return (label, function)


LISTS = "mammoth.js README, pandoc manual"
MAMMOTH = "mammoth.js README"
PANDOC = "pandoc manual"
SPEC = "ECMA-376"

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
            check(
                "top level counts 1, 2, 3",
                all_of(numbered("Alpha", 1), numbered("Beta", 2), numbered("Gamma", 3)),
            ),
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
                table_cells(
                    {(r, c): text for r, row in enumerate(SIMPLE_TABLE) for c, text in enumerate(row)}
                ),
            )
        ],
    ),
    Feature(
        "merged cells",
        build_merged_table,
        [
            check("other cells keep their grid columns", table_cells(MERGED_CELLS)),
            check("merged text is kept", all_of(contains("Wide"), contains("Tall"))),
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
            check("body links to the note definition", points_to("Ibis note text")),
        ],
    ),
    Feature(
        "endnotes",
        lambda rng: build_notes("endnote", rng),
        [
            check("endnote text is present", contains("Kiwi note text")),
            check("body text is present", contains("Body sentence with a note")),
            check("body links to the note definition", points_to("Kiwi note text")),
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
    Feature(
        "image alt text",
        build_image,
        [check("image carries its alt text", image("Tapir photo description"))],
    ),
    Feature(
        "text boxes",
        build_text_box,
        [
            check("text box words are present", contains("Badger text box words")),
            check(
                "surrounding text is present",
                all_of(contains("Text before the box."), contains("Text after the box.")),
            ),
        ],
    ),
    Feature(
        "tracked insertions",
        build_tracked,
        [
            check("inserted text is present", contains("Marmot fresh words")),
            check(
                "unchanged text is present",
                all_of(contains("Kept start."), contains("Kept end.")),
            ),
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
            check(
                "field instructions do not leak", all_of(absent("MERGEFORMAT"), absent("NUMPAGES"))
            ),
        ],
    ),
    Feature(
        "nested table",
        build_nested_table,
        [
            check("outer cells keep their place", table_cells(NESTED_PLAIN)),
            check(
                "inner table stays a table inside the outer cell",
                nested_table(NESTED_PLAIN, (1, 1), NESTED_INNER),
            ),
            check("inner text is kept", contains("Inner 4")),
        ],
        LISTS,
    ),
    Feature(
        "embedded image kept",
        build_picture,
        [
            check("the picture itself is saved or inlined", picture_kept(PICTURE)),
            check("the Markdown shows the picture", picture_shown(PICTURE)),
        ],
        LISTS,
        keeps_images=True,
    ),
    Feature(
        "strikethrough",
        build_styled("<w:strike/>", "Okapi struck words"),
        [
            check("phrase is struck", strike("Okapi struck words")),
            check("text kept", contains("Okapi struck words")),
        ],
        MAMMOTH,
    ),
    Feature(
        "underline",
        build_styled('<w:u w:val="single"/>', "Ferret lined words"),
        [
            check("phrase is underlined", underline("Ferret lined words")),
            check("text kept", contains("Ferret lined words")),
        ],
        MAMMOTH,
    ),
    Feature(
        "superscript",
        build_styled('<w:vertAlign w:val="superscript"/>', "Newt raised"),
        [
            check("phrase is superscript", superscript("Newt raised")),
            check("text kept", contains("Newt raised")),
        ],
        MAMMOTH,
    ),
    Feature(
        "subscript",
        build_styled('<w:vertAlign w:val="subscript"/>', "Newt lowered"),
        [
            check("phrase is subscript", subscript("Newt lowered")),
            check("text kept", contains("Newt lowered")),
        ],
        MAMMOTH,
    ),
    Feature(
        "small caps",
        build_styled("<w:smallCaps/>", "Dingo small capitals"),
        [
            check("phrase is in small caps", small_caps("Dingo small capitals")),
            check("text kept", contains("Dingo small capitals")),
        ],
        PANDOC,
    ),
    Feature(
        "line breaks",
        build_line_break,
        [
            check("both lines are kept", all_of(contains("Heron first line"), contains("Heron second line"))),
            check("the lines are separate", separate_lines("Heron first line", "Heron second line")),
        ],
        MAMMOTH,
    ),
    Feature(
        "heading from outline level",
        build_outline,
        [
            check("outline level 2 is a level 2 heading", heading(2, "Marlin chapter title")),
            check("body paragraph is not a heading", not_heading("Plain body words follow the chapter.")),
        ],
        SPEC,
    ),
    Feature(
        "symbol characters",
        build_symbols,
        [
            check("Symbol font alpha is kept", between("Before", "α", "middle")),
            check("Wingdings check mark is kept", between("middle", "✓✔", "after.")),
        ],
        SPEC,
    ),
    Feature(
        "table header row",
        build_header_row,
        [
            check("first row cells are header cells", header_cells({(0, 0): "Name", (0, 1): "Qty"})),
            check("body cells sit in their rows", table_cells(HEADER_TABLE)),
        ],
        SPEC,
    ),
    Feature(
        "list numbering restart",
        build_restart,
        [
            check("first list counts 1, 2", all_of(numbered("Alpha", 1), numbered("Beta", 2))),
            check("second list restarts at 1", numbered("Gamma", 1)),
            check("second list counts 2", numbered("Delta", 2)),
        ],
        LISTS,
    ),
    Feature(
        "bookmark link",
        build_bookmark_link,
        [
            check("link points inside the document", internal_link(BOOKMARK_LABEL)),
            check("the target is in the document", points_to(BOOKMARK_TEXT)),
        ],
        LISTS,
    ),
    Feature(
        "cell lists and paragraphs",
        build_cell_blocks,
        [
            check("table cells stay in place", table_cells(CELL_TABLE)),
            check("the cell keeps both paragraphs", cell_text(CELL_PARAGRAPHS)),
            check(
                "the cell holds a real list of both items",
                cell_list(CELL_PARAGRAPHS, CELL_ITEMS),
            ),
        ],
        LISTS,
    ),
    Feature(
        "highlight",
        build_styled('<w:highlight w:val="yellow"/>', HIGHLIGHT_PHRASE),
        [check("phrase is marked as highlighted", highlighted(HIGHLIGHT_PHRASE))],
        LISTS,
    ),
    Feature(
        "equations",
        build_equation,
        [
            check("the equation is written as math", equation_symbols("z", "p", "q", "x", "2")),
            check("the fraction has p over q", equation_has(tex_fraction("p", "q"), "mfrac", "p", "q")),
            check("the power is x to the 2", equation_has(tex_power("x", "2"), "msup", "x", "2")),
        ],
        "pandoc manual, ECMA-376",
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


def score(docs_by_feature):
    return {
        feature.name: [
            (label, bool(function(docs_by_feature[feature.name]))) for label, function in feature.checks
        ]
        for feature in FEATURES
    }


SENTENCE = "Before {} middle {} after."


def headings_as(template):
    return "\n\n".join(template.format(n=n, hashes="#" * n, text=HEADINGS[n - 1]) for n in range(1, 7))



NOTE = "Body sentence with a note[^1] and its end.\n\n[^1]: {}"
MAMMOTH_NOTE = (
    'Body sentence with a note<sup><a href="#footnote-1" id="footnote-ref-1">[1]</a></sup> '
    'and its end.\n\n1. <a id="footnote-1"></a>{} [↑](#footnote-ref-1)'
)
HTML_NOTE = (
    'Body sentence with a note<sup><a href="#n1">1</a></sup> and its end.\n\n'
    '<ol><li id="n1">{}</li></ol>'
)
LINK_PAIR = "[Gecko handbook]({}) [Heron index](https://example.net/a-b/c?d=1)"
GECKO = "https://example.org/spec/index.html"

NESTED_HTML = (
    "<table><tr><td>Outer A</td><td>Outer B</td></tr>"
    "<tr><td>Outer C</td><td>Outer D<table><tr><td>Inner 1</td><td>Inner 2</td></tr>"
    "<tr><td>Inner 3</td><td>Inner 4</td></tr></table></td></tr></table>"
)
FLAT_TABLES = (
    "| Outer A | Outer B |\n| - | - |\n| Outer C | Outer D |\n\n"
    "| Inner 1 | Inner 2 |\n| - | - |\n| Inner 3 | Inner 4 |"
)
PICTURE_URI = "data:image/png;base64," + base64.b64encode(PICTURE).decode()


def reencoded_picture(filter_type):
    width, height, pixels = decode_png(PICTURE)
    stride = width * 3
    rows = b""
    previous = bytes(stride)
    for row in range(height):
        line = pixels[row * stride : (row + 1) * stride]
        if filter_type == 2:
            coded = bytes((line[i] - previous[i]) & 255 for i in range(stride))
        else:
            coded = bytes((line[i] - (line[i - 3] if i >= 3 else 0)) & 255 for i in range(stride))
        rows += bytes([filter_type]) + coded
        previous = line

    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(rows, 9))
        + chunk(b"IEND", b"")
    )


OTHER_PICTURE = png(random.Random(7), 12)

ACCEPTED = {
    "headings 1 to 6": [
        headings_as("{hashes} {text}"),
        "\n\n".join(
            [f"{HEADINGS[0]}\n===", f"{HEADINGS[1]}\n---"]
            + [f"{'#' * n} **{HEADINGS[n - 1]}** #" for n in range(3, 7)]
        ),
        headings_as("   {hashes} {text}"),
        headings_as("<h{n}>{text}</h{n}>"),
    ],
    "bold": [
        SENTENCE.format(*pair)
        for pair in [
            ("**Zebra stripes**", "Lemur tails"),
            ("__Zebra stripes__", "Lemur tails"),
            ("<strong>Zebra stripes</strong>", "Lemur tails"),
            ("***Zebra stripes***", "Lemur tails"),
            ("**Zebra\nstripes**", "Lemur tails"),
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
        "*   Fruit\n    *   Apple\n        *   Green apple\n*   Vegetable",
        "+ Fruit\n  + Apple\n    + Green apple\n+ Vegetable",
        "- Fruit\n\n  - Apple\n\n    - Green apple\n\n- Vegetable",
        "<ul><li>Fruit<ul><li>Apple<ul><li>Green apple</li></ul></li></ul></li><li>Vegetable</li></ul>",
    ],
    "nested numbers": [
        "1. Alpha\n    1. Alpha one\n    2. Alpha two\n2. Beta\n3. Gamma",
        "1) Alpha\n\t1) Alpha one\n\t2) Alpha two\n2) Beta\n3) Gamma",
        "1. Alpha\n   1. Alpha one\n   1. Alpha two\n1. Beta\n1. Gamma",
        "1. Alpha\n   1. Alpha one\n   2. Alpha two\n7. Beta\n9. Gamma",
    ],
    "numbered list start": [
        "4. Fourth item\n5. Fifth item\n6. Sixth item",
        "4. Fourth item\n4. Fifth item\n4. Sixth item",
        "4) Fourth item\n9) Fifth item\n1) Sixth item",
        '<ol start="4"><li>Fourth item</li><li>Fifth item</li><li>Sixth item</li></ol>',
    ],
    "simple table": [
        "| Fruit | Count | Price |\n| --- | --- | --- |\n| Mango | 3 | 1.20 |\n| Papaya | 5 | 2.40 |",
        "Fruit | Count | Price\n:-- | --: | ---\nMango | 3 | 1.20\nPapaya | 5 | 2.40",
        "<table><tr><th>Fruit</th><th>Count</th><th>Price</th></tr>"
        "<tr><td>Mango</td><td>3</td><td>1.20</td></tr>"
        "<tr><td>Papaya</td><td>5</td><td>2.40</td></tr></table>",
        "|   |   |   |\n| --- | --- | --- |\n| Fruit | Count | Price |\n"
        "| Mango | 3 | 1.20 |\n| Papaya | 5 | 2.40 |",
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
        LINK_PAIR.format(GECKO),
        '[Gecko handbook](https://example.org/spec/index.html) '
        '[Heron index](<https://example.net/a-b/c?d=1> "title")',
        "[Gecko handbook][1] [Heron index]\n\n[1]: https://example.org/spec/index.html\n"
        "[heron index]: https://example.net/a-b/c?d=1",
        '<a href="https://example.org/spec/index.html">Gecko handbook</a> '
        '<a href="https://example.net/a-b/c?d=1">Heron index</a>',
    ],
    "footnotes": [
        NOTE.format("Ibis note text"),
        MAMMOTH_NOTE.format("Ibis note text"),
        HTML_NOTE.format("Ibis note text"),
    ],
    "endnotes": [
        NOTE.format("Kiwi note text"),
        MAMMOTH_NOTE.format("Kiwi note text"),
        HTML_NOTE.format("Kiwi note text"),
    ],
    "image alt text": [
        "![Tapir photo description](media/image1.png)",
        '<img src="x" alt="Tapir photo description">',
        '![Tapir photo description][pic]\n\n[pic]: media/image1.png',
    ],
    "nested table": [NESTED_HTML],
    "embedded image kept": [
        (f"![Lynx](<{PICTURE_URI}>)", {}),
        ("![Lynx](media/image1.png)", {"media/image1.png": PICTURE}),
        ("![Lynx](media/image1.png)", {"media/image1.png": reencoded_picture(2)}),
        ("![Lynx](media/image1.png)", {"media/image1.png": reencoded_picture(1)}),
        ('<img src="my%20media/image1.png">', {"my media/image1.png": PICTURE}),
    ],
    "strikethrough": [
        "Before ~~Okapi struck words~~ after.",
        "Before <del>Okapi struck words</del> after.",
        "Before <s>Okapi struck words</s> after.",
    ],
    "underline": [
        "Before <u>Ferret lined words</u> after.",
        'Before <span style="text-decoration: underline">Ferret lined words</span> after.',
    ],
    "superscript": ["Before <sup>Newt raised</sup> after."],
    "subscript": ["Before <sub>Newt lowered</sub> after."],
    "small caps": [
        'Before <span class="smallcaps">Dingo small capitals</span> after.',
        'Before <span style="font-variant: small-caps">Dingo small capitals</span> after.',
    ],
    "line breaks": [
        "Heron first line  \nHeron second line",
        "Heron first line\\\nHeron second line",
        "Heron first line<br>Heron second line",
        "Heron first line\n\nHeron second line",
    ],
    "heading from outline level": [
        "## Marlin chapter title\n\nPlain body words follow the chapter.",
        "Marlin chapter title\n---\n\nPlain body words follow the chapter.",
    ],
    "symbol characters": [
        "Before α middle ✓ after.",
        "Before α middle ✔ after.",
    ],
    "table header row": [
        "| Name | Qty |\n| --- | --- |\n| Plum | 7 |\n| Fig | 9 |",
        "<table><thead><tr><th>Name</th><th>Qty</th></tr></thead><tbody>"
        "<tr><td>Plum</td><td>7</td></tr><tr><td>Fig</td><td>9</td></tr></tbody></table>",
    ],
    "list numbering restart": [
        "1. Alpha\n2. Beta\n\nBetween the two lists.\n\n1. Gamma\n2. Delta",
        "1. Alpha\n1. Beta\n\nBetween the two lists.\n\n1. Gamma\n7. Delta",
    ],
    "bookmark link": [
        "[Jump to the pangolin target](#PangolinMark)\n\n"
        '<span id="PangolinMark">Pangolin target paragraph</span>',
        "[Jump to the pangolin target](#PangolinMark)\n\n"
        '<a id="PangolinMark"></a>Pangolin target paragraph',
    ],
    "cell lists and paragraphs": [
        "| Name | Notes |\n| --- | --- |\n| Alpha | First paragraph in cell.<br>Second paragraph in cell."
        "<ul><li>bullet one</li><li>bullet two</li></ul> |",
        "<table><thead><tr><th>Name</th><th>Notes</th></tr></thead><tbody><tr><td>Alpha</td>"
        "<td><p>First paragraph in cell.</p><p>Second paragraph in cell.</p>"
        "<ul><li>bullet one</li><li>bullet two</li></ul></td></tr></tbody></table>",
        "<table><tr><td>Name</td><td>Notes</td></tr><tr><td>Alpha</td><td>First paragraph in cell."
        "<br>Second paragraph in cell.<ol><li><p>bullet one</p></li><li><p>bullet two</p></li></ol>"
        "</td></tr></table>",
        "<table><tr><th>Name</th><th>Notes</th></tr><tr><td>Alpha</td><td><div>First paragraph "
        "in cell.</div><div>Second paragraph in cell.</div><ul><li>bullet one</li>"
        "<li>bullet two</li></ul></td></tr></table>",
    ],
    "highlight": [
        "Before <mark>Quokka highlighted phrase</mark> after.",
        'Before <span class="highlight">Quokka highlighted phrase</span> after.',
        'Before <span class="mark">Quokka highlighted phrase</span> after.',
        'Before <span style="background-color: yellow">Quokka highlighted phrase</span> after.',
        'Before <span style="background:yellow;">Quokka highlighted phrase</span> after.',
        'Before <span class="highlighted yellow">Quokka highlighted phrase</span> after.',
    ],
    "equations": [
        "The relation $z = \\frac{p}{q} + x^{2}$ holds.",
        "The relation\n\n$$\nz = \\dfrac{p}{q} + x^2\n$$",
        "The relation $z = {p \\over q} + {x}^{2}$ holds.",
        "The relation $z=\\frac pq+x^{ 2 }$ holds.",
        "The relation $z = \\tfrac{ p }{ q } + x ^ 2$ holds.",
        "The relation $`z = \\frac{p}{q} + x^{2}`$ holds.",
        "The relation\n\n```math\nz = \\frac{p}{q} + x^{2}\n```",
        "The relation <math><mi>z</mi><mo>=</mo><mfrac><mi>p</mi><mi>q</mi></mfrac><mo>+</mo>"
        "<msup><mi>x</mi><mn>2</mn></msup></math> holds.",
        'The relation <span class="math inline">\\(z = \\frac{p}{q} + x^{2}\\)</span> holds.',
        'The relation <math><semantics><mrow><mi>z</mi><mo>=</mo><mfrac><mrow><mi>p</mi></mrow>'
        "<mrow><mi>q</mi></mrow></mfrac><mo>+</mo><msup><mi>x</mi><mn>2</mn></msup></mrow>"
        "</semantics></math> holds.",
    ],
}

REJECTED = {
    "headings 1 to 6": [
        headings_as("## {text}"),
        headings_as("```\n{hashes} {text}\n```"),
        headings_as("{hashes}{text}"),
        headings_as("    {hashes} {text}"),
        headings_as("<!-- {hashes} {text} -->"),
        headings_as("&#35; {text}"),
        headings_as("\\{hashes} {text}"),
    ],
    "bold": [
        SENTENCE.format("Zebra stripes", "Lemur tails"),
        SENTENCE.format("*Zebra stripes*", "x"),
        SENTENCE.format("\\*\\*Zebra stripes\\*\\*", "Lemur tails"),
        SENTENCE.format("** Zebra stripes **", "Lemur tails"),
        SENTENCE.format("`**Zebra stripes**`", "Lemur tails"),
        "```\n" + SENTENCE.format("**Zebra stripes**", "Lemur tails") + "\n```",
        SENTENCE.format("**Zebra** stripes", "Lemur tails"),
    ],
    "italic": [
        SENTENCE.format("x", "Lemur tails"),
        SENTENCE.format("x", "**Lemur tails**"),
        SENTENCE.format("x", "x_Lemur tails_x"),
        SENTENCE.format("x", "\\*Lemur tails\\*"),
        SENTENCE.format("x", "* Lemur tails *"),
    ],
    "nested bullets": [
        "- Fruit\n- Apple\n- Green apple\n- Vegetable",
        "- Fruit\n - Apple\n  - Green apple\n- Vegetable",
        "```\n- Fruit\n  - Apple\n    - Green apple\n- Vegetable\n```",
        "1. Fruit\n   1. Apple\n      1. Green apple\n2. Vegetable",
        "    - Fruit\n      - Apple\n        - Green apple\n    - Vegetable",
        "- Fruit\n  - Apple\n  - Green apple\n- Vegetable",
    ],
    "nested numbers": [
        "1. Alpha\n1. Alpha one\n2. Alpha two\n2. Beta\n3. Gamma",
        "1. Alpha\n 1. Alpha one\n 2. Alpha two\n2. Beta\n3. Gamma",
        "```\n1. Alpha\n   1. Alpha one\n   2. Alpha two\n2. Beta\n3. Gamma\n```",
        "1. Alpha\n   1. Alpha one\n   2. Alpha two\n\nPause\n\n1. Beta\n2. Gamma",
        "- Alpha\n  - Alpha one\n  - Alpha two\n- Beta\n- Gamma",
    ],
    "numbered list start": [
        "1. Fourth item\n2. Fifth item\n3. Sixth item",
        "4. Fourth item\n\nBreak\n\n1. Fifth item\n2. Sixth item",
        "```\n4. Fourth item\n5. Fifth item\n6. Sixth item\n```",
        "4 Fourth item\n5 Fifth item\n6 Sixth item",
    ],
    "simple table": [
        "Fruit\tCount\tPrice\nMango\t3\t1.20\nPapaya\t5\t2.40",
        "```\n| Fruit | Count | Price |\n| --- | --- | --- |\n| Mango | 3 | 1.20 |\n| Papaya | 5 | 2.40 |\n```",
        "    | Fruit | Count | Price |\n    | --- | --- | --- |\n    | Mango | 3 | 1.20 |\n    | Papaya | 5 | 2.40 |",
        "| Fruit | Count | Price |\n| --- | --- |\n| Mango | 3 | 1.20 |\n| Papaya | 5 | 2.40 |",
        "| Fruit | Count | Price |\n| Mango | 3 | 1.20 |\n| Papaya | 5 | 2.40 |",
        "| Fruit | Count | Price |\n| --- | --- | --- |\n| Mango | 3 | 1.20 |\n| Papaya | 2.40 | 5 |",
    ],
    "merged cells": [
        "| Wide | R0C2 |\n| - | - |\n| R1C0 | R1C1 | R1C2 |\n| Tall | R2C1 | R2C2 |\n| R3C1 | R3C2 |",
        "| Wide | R0C2 |\n| - | - |\n| R1C0 | R1C1 | R1C2 |\n| Tall | R2C1 | R2C2 |\n| R3C1 | R3C2 |\n",
    ],
    "hyperlinks": [
        "Gecko handbook https://example.org/spec/index.html Heron index",
        "`[Gecko handbook](https://example.org/spec/index.html)` [Heron index](https://example.net/a-b/c?d=1)",
        "[Gecko handbook][1] [Heron index](https://example.net/a-b/c?d=1)",
        LINK_PAIR.format("https://example.org/other"),
        "\\[Gecko handbook\\](https://example.org/spec/index.html) [Heron index](https://example.net/a-b/c?d=1)",
        "```\n" + LINK_PAIR.format(GECKO) + "\n```",
        "[Gecko handbook](https://example.org/spec/index.html) <https://example.net/a-b/c?d=1>",
    ],
    "footnotes": [
        "Body sentence with a note and its end.\n\nIbis note text",
        "Body sentence with a note[^1] and its end.",
        "Body sentence with a note and its end.\n\n[^1]: Ibis note text",
        "Body sentence with a note[^1] and its end.\n\n[^1]: Other words\n\nIbis note text",
        'Body sentence with a note<sup><a href="#n1">1</a></sup> and its end.\n\n'
        '<ol><li id="n2">Ibis note text</li></ol>',
        "```\n" + NOTE.format("Ibis note text") + "\n```",
    ],
    "endnotes": [
        "Body sentence with a note and its end.\n\nKiwi note text",
        "Body sentence with a note[^1] and its end.",
    ],
    "image alt text": [
        "![](media/image1.png) Tapir photo description",
        "```\n![Tapir photo description](media/image1.png)\n```",
        "`![Tapir photo description](media/image1.png)`",
        "![Tapir photo description][missing]",
    ],
    "tracked deletions": ["Kept start. Stoat stale words Kept end."],
    "nested table": [
        FLAT_TABLES,
        "| Outer A | Outer B |\n| - | - |\n| Outer C | Outer D Inner 1 Inner 2 Inner 3 Inner 4 |",
        "```\n" + NESTED_HTML + "\n```",
        "<table><tr><td>Outer A</td><td>Outer B</td></tr><tr><td>Outer C</td><td>Outer D</td></tr></table>"
        "<table><tr><td>Inner 1</td><td>Inner 2</td></tr><tr><td>Inner 3</td><td>Inner 4</td></tr></table>",
    ],
    "embedded image kept": [
        ("![Lynx](word/media/image1.png)", {}),
        ("![Lynx](data:image/png;base64...)", {}),
        ("![Lynx](media/image1.png)", {}),
        ("![Lynx](media/image1.png)", {"media/image1.png": OTHER_PICTURE}),
        ("Lynx", {"media/image1.png": PICTURE}),
        ("```\n![Lynx](media/image1.png)\n```", {"media/image1.png": PICTURE}),
        ("![Lynx](media/image1.png)", {"media/image1.png": PICTURE[:-20]}),
    ],
    "strikethrough": [
        "Before Okapi struck words after.",
        "Before ~Okapi struck words~ after.",
        "Before ~~ Okapi struck words ~~ after.",
        "Before `~~Okapi struck words~~` after.",
        "Before <ins>Okapi struck words</ins> after.",
    ],
    "underline": [
        "Before Ferret lined words after.",
        "Before _Ferret lined words_ after.",
        "Before <u>Ferret</u> lined words after.",
    ],
    "superscript": ["Before Newt raised after.", "Before ^Newt raised^ after.", "Before <sub>Newt raised</sub> after."],
    "subscript": ["Before Newt lowered after.", "Before ~Newt lowered~ after.", "Before <sup>Newt lowered</sup> after."],
    "small caps": [
        "Before Dingo small capitals after.",
        "Before [Dingo small capitals]{.smallcaps} after.",
        'Before <span class="other">Dingo small capitals</span> after.',
    ],
    "line breaks": [
        "Heron first line\nHeron second line",
        "Heron first line Heron second line",
        "Heron first line \nHeron second line",
        "Heron first line\n    Heron second line",
        "```\nHeron first line\nHeron second line\n```",
        "Heron first line",
    ],
    "heading from outline level": [
        "# Marlin chapter title\n\nPlain body words follow the chapter.",
        "Marlin chapter title\n\nPlain body words follow the chapter.",
        "## Marlin chapter title\n\n## Plain body words follow the chapter.",
        "```\n## Marlin chapter title\n```\n\nPlain body words follow the chapter.",
        "### Marlin chapter title\n\nPlain body words follow the chapter.",
    ],
    "symbol characters": [
        "Before  middle  after.",
        "Before  middle  after.",
        "Before α middle after.",
        "Before a middle ü after.",
    ],
    "table header row": [
        "<table><tr><td>Name</td><td>Qty</td></tr><tr><td>Plum</td><td>7</td></tr><tr><td>Fig</td><td>9</td></tr></table>",
        "|  |  |\n| --- | --- |\n| Name | Qty |\n| Plum | 7 |\n| Fig | 9 |",
        "Name\tQty\nPlum\t7\nFig\t9",
        "| Name | Qty |\n| --- | --- |\n| Plum | 7 |",
    ],
    "list numbering restart": [
        "1. Alpha\n2. Beta\n\nBetween the two lists.\n\n3. Gamma\n4. Delta",
        "1. Alpha\n2. Beta\n\n1. Gamma\n2. Delta",
        "1. Alpha\n2. Beta\n\nBetween the two lists.\n\n- Gamma\n- Delta",
        "```\n1. Alpha\n2. Beta\n\nBetween the two lists.\n\n1. Gamma\n2. Delta\n```",
    ],
    "bookmark link": [
        "[Jump to the pangolin target](#Elsewhere)\n\n"
        '<span id="PangolinMark">Pangolin target paragraph</span>',
        "[Jump to the pangolin target](#PangolinMark)\n\nPangolin target paragraph",
        "[Jump to the pangolin target](https://example.org/#PangolinMark)\n\n"
        '<span id="PangolinMark">Pangolin target paragraph</span>',
        "Jump to the pangolin target\n\n"
        '<span id="PangolinMark">Pangolin target paragraph</span>',
        "[Jump to the pangolin target](#PangolinMark) "
        '<span id="PangolinMark">Pangolin target paragraph</span>',
    ],
    "cell lists and paragraphs": [
        "| Name | Notes |\n| --- | --- |\n| Alpha | First paragraph in cell.<br>Second paragraph in cell."
        "<br>- bullet one<br>- bullet two |",
        "| Name | Notes |\n| --- | --- |\n| Alpha | First paragraph in cell.<br>Second paragraph in cell."
        "<br>• bullet one<br>• bullet two |",
        "| Name | Notes |\n| --- | --- |\n| Alpha | First paragraph in cell.<br>Second paragraph in cell."
        " |\n\n- bullet one\n- bullet two",
        "<table><tr><td>Name</td><td>Notes</td></tr><tr><td>Alpha</td><td><p>First paragraph in cell."
        "</p><ul><li>bullet one</li><li>bullet two</li></ul></td></tr></table>",
        "<table><tr><td>Name</td><td>Notes</td></tr><tr><td>Alpha</td><td><p>First paragraph in cell."
        "</p><p>Second paragraph in cell.</p><ul><li>bullet one</li></ul></td></tr></table>",
        "<table><tr><td>Name</td><td>Notes</td></tr><tr><td>Alpha</td><td><p>First paragraph in cell."
        "</p><p>Second paragraph in cell.</p><ul><li>bullet one</li><li>bullet other</li></ul>"
        "</td></tr></table>",
        "<table><tr><td>Name</td><td>Notes</td></tr><tr><td>Alpha<ul><li>bullet one</li>"
        "<li>bullet two</li></ul></td><td>First paragraph in cell.<br>Second paragraph in cell."
        "</td></tr></table>",
        "```\n<table><tr><td>Name</td><td>Notes</td></tr><tr><td>Alpha</td><td>First paragraph in "
        "cell.<br>Second paragraph in cell.<ul><li>bullet one</li><li>bullet two</li></ul></td></tr>"
        "</table>\n```",
        "Name Notes Alpha First paragraph in cell. Second paragraph in cell. bullet one bullet two",
    ],
    "highlight": [
        "Before Quokka highlighted phrase after.",
        "Before ==Quokka highlighted phrase== after.",
        "Before **Quokka highlighted phrase** after.",
        "Before <mark>Quokka</mark> highlighted phrase after.",
        "Before <mark>Quokka highlighted phrase and more</mark> after.",
        'Before <span class="smallcaps">Quokka highlighted phrase</span> after.',
        'Before <span style="color: yellow">Quokka highlighted phrase</span> after.',
        'Before <span class="marker">Quokka highlighted phrase</span> after.',
        "```\nBefore <mark>Quokka highlighted phrase</mark> after.\n```",
        "Before `<mark>Quokka highlighted phrase</mark>` after.",
    ],
    "equations": [
        "The relation z = p q x 2 holds.",
        "The relation z = p/q + x2 holds.",
        "The relation z = \\frac{p}{q} + x^{2} holds.",
        "The relation $z = p / q + x^{2}$ holds.",
        "The relation $z = \\frac{q}{p} + x^{2}$ holds.",
        "The relation $z = \\frac{p}{q} + x_{2}$ holds.",
        "The relation $z = \\frac{p}{q} + 2^{x}$ holds.",
        "The relation $z = \\frac{p}{q}$ holds, and x^{2} follows.",
        "The relation $z = x^{2}$ holds.",
        "The relation $z = \\frac{pq}{r} + x^{2}$ holds.",
        "The relation `$z = \\frac{p}{q} + x^{2}$` holds.",
        "```\n$z = \\frac{p}{q} + x^{2}$\n```",
        "```\nz = \\frac{p}{q} + x^{2}\n```",
        "The relation `z = \\frac{p}{q} + x^{2}` holds.",
        "The relation $`z = \\frac{q}{p} + x^{2}`$ holds.",
        "The relation $ `z = \\frac{p}{q} + x^{2}` $ holds.",
        "```python\nz = \\frac{p}{q} + x^{2}\n```",
        "The relation <math><mi>z</mi><mo>=</mo><mfrac><mi>q</mi><mi>p</mi></mfrac><mo>+</mo>"
        "<msup><mi>x</mi><mn>2</mn></msup></math> holds.",
        "<mfrac><mi>p</mi><mi>q</mi></mfrac><msup><mi>x</mi><mn>2</mn></msup>",
        "The relation $z = \\frac{p}{q}$ holds, and $x^{2}$ follows.",
    ],
}


def passes(feature, markdown, files=None):
    if files is None:
        return all(function(Doc(markdown)) for _, function in feature.checks)
    with tempfile.TemporaryDirectory() as directory:
        for name, data in files.items():
            path = Path(directory) / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
        doc = Doc(markdown, base=directory, media=directory)
        return all(function(doc) for _, function in feature.checks)


def split(sample):
    return sample if isinstance(sample, tuple) else (sample, None)


def selftest():
    by_name = {feature.name: feature for feature in FEATURES}
    problems = []
    for name, samples in ACCEPTED.items():
        for sample in samples:
            markdown, files = split(sample)
            if not passes(by_name[name], markdown, files):
                problems.append(f"{name}: valid rendering rejected: {markdown[:70]!r}")
    for name, samples in REJECTED.items():
        for sample in samples:
            markdown, files = split(sample)
            if passes(by_name[name], markdown, files):
                problems.append(f"{name}: wrong rendering accepted: {markdown[:70]!r}")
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
