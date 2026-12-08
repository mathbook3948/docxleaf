import io
import json
import os
import statistics
import sys
import time

USAGE = (
    "usage: python_bench.py <tool> time <file.docx> <runs> | once <file.docx> "
    "| convert <file.docx> | convert-images <file.docx> <directory> | noop"
)
TOOLS = ("markitdown", "python-docx", "docx2python", "docling")


def markitdown_converter():
    from markitdown import MarkItDown

    converter = MarkItDown()
    return lambda data, media=None: converter.convert_stream(
        io.BytesIO(data), file_extension=".docx", keep_data_uris=media is not None
    ).markdown


def python_docx_converter():
    from docx import Document
    from docx.table import Table
    from docx.text.paragraph import Paragraph

    def paragraph_line(paragraph):
        name = paragraph.style.name if paragraph.style is not None else ""
        if name.startswith("Heading ") and name[8:].isdigit():
            return "#" * int(name[8:]) + " " + paragraph.text
        return paragraph.text

    def lines(document):
        for child in document.element.body.iterchildren():
            if child.tag.endswith("}p"):
                yield paragraph_line(Paragraph(child, document))
            elif child.tag.endswith("}tbl"):
                for row in Table(child, document).rows:
                    yield "\t".join(cell.text for cell in row.cells)

    return lambda data, media=None: "\n\n".join(lines(Document(io.BytesIO(data))))


def docx2python_converter():
    from docx2python import docx2python

    def convert(data, media=None):
        with docx2python(io.BytesIO(data), image_folder=media) as result:
            return result.text

    return convert


def docling_converter():
    from docling.datamodel.base_models import DocumentStream
    from docling.document_converter import DocumentConverter
    from docling_core.types.doc import ImageRefMode

    converter = DocumentConverter()

    def convert(data, media=None):
        document = converter.convert(
            DocumentStream(name="input.docx", stream=io.BytesIO(data))
        ).document
        if media is None:
            return document.export_to_markdown()
        return document.export_to_markdown(image_mode=ImageRefMode.EMBEDDED)

    return convert


CONVERTERS = {
    "markitdown": markitdown_converter,
    "python-docx": python_docx_converter,
    "docx2python": docx2python_converter,
    "docling": docling_converter,
}


def peak():
    try:
        with open("/proc/self/status") as status:
            for line in status:
                if line.startswith("VmHWM:"):
                    kib = int(line.split()[1])
                    print(json.dumps({"peak_rss_kib": kib}, separators=(",", ":")))
    except OSError:
        pass


def main(args):
    if len(args) < 2 or args[0] not in TOOLS:
        print(USAGE, file=sys.stderr)
        return 2
    tool, mode, rest = args[0], args[1], args[2:]
    if mode == "noop" and not rest:
        CONVERTERS[tool]()
        peak()
        return 0
    arity = {"time": 2, "convert-images": 2}.get(mode, 1)
    if mode not in ("once", "time", "convert", "convert-images") or len(rest) != arity:
        print(USAGE, file=sys.stderr)
        return 2
    convert = CONVERTERS[tool]()
    with open(rest[0], "rb") as file:
        data = file.read()
    if mode == "convert":
        sys.stdout.buffer.write(convert(data).encode())
        return 0
    if mode == "convert-images":
        os.makedirs(rest[1], exist_ok=True)
        sys.stdout.buffer.write(convert(data, rest[1]).encode())
        return 0
    if mode == "once":
        convert(data)
        peak()
        return 0
    millis = []
    output_bytes = 0
    convert(data)
    for _ in range(int(rest[1])):
        start = time.perf_counter()
        output_bytes = len(convert(data).encode())
        millis.append((time.perf_counter() - start) * 1000)
    print(
        json.dumps(
            {
                "median_ms": round(statistics.median(millis), 3),
                "min_ms": round(min(millis), 3),
                "output_bytes": output_bytes,
            },
            separators=(",", ":"),
        )
    )
    return 0


sys.exit(main(sys.argv[1:]))
