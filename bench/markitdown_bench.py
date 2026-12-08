import io
import json
import statistics
import sys
import time

from markitdown import MarkItDown

USAGE = "usage: markitdown_bench.py time <file.docx> <runs> | once <file.docx> | noop"


def convert(converter, data):
    result = converter.convert_stream(io.BytesIO(data), file_extension=".docx")
    return len(result.markdown.encode())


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
    if args == ["noop"]:
        peak()
        return 0
    if len(args) not in (2, 3) or args[0] not in ("once", "time"):
        print(USAGE, file=sys.stderr)
        return 2
    converter = MarkItDown()
    with open(args[1], "rb") as file:
        data = file.read()
    if args[0] == "once":
        convert(converter, data)
        peak()
        return 0
    millis = []
    output_bytes = 0
    convert(converter, data)
    for _ in range(int(args[2])):
        start = time.perf_counter()
        output_bytes = convert(converter, data)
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
