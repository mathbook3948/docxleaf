import datetime
import hashlib
import importlib.metadata
import json
import math
import os
import platform
import re
import shutil
import statistics
import subprocess
import sys
import tarfile
import time
import urllib.request
from dataclasses import dataclass, field
from pathlib import Path

BENCH = Path(__file__).resolve().parent
ROOT = BENCH.parent
VENV = BENCH / ".venv"
VENV_DOCLING = BENCH / ".venv-docling"
INPUTS = BENCH / "inputs"
QUALITY_INPUTS = INPUTS / "quality"
WORK = BENCH / "work"
TOOLS_DIR = BENCH / "tools"
RESULTS = BENCH / "results.md"
BIN = "Scripts" if os.name == "nt" else "bin"
PYTHON = VENV / BIN / "python"
PYTHON_DOCLING = VENV_DOCLING / BIN / "python"
SPAWN = BENCH / "spawn.py"
RUST_BINARY = ROOT / "target" / "release" / "docxleaf-bench"
PANDOC_VERSION = "3.8.2"
PANDOC_ARCHIVE = f"pandoc-{PANDOC_VERSION}-linux-amd64.tar.gz"
PANDOC_URL = f"https://github.com/jgm/pandoc/releases/download/{PANDOC_VERSION}/{PANDOC_ARCHIVE}"
PANDOC_SHA256 = "3252c5fd8234925f46973f4f17f852ccda64777a0c631d5735861c7eb4d69132"
TARGET_SECONDS = 2.0
MINIMUM_RUNS = 5
MEMORY_SAMPLES = 7
WHOLE_PROCESS_RUNS = 10
QUALITY_ONLY_RESULTS = WORK / "quality-only.md"
PROCESS_TIMEOUT = 1800
INPUT_NAMES = ["small", "report", "tables"]


@dataclass
class Tool:
    name: str
    version: str
    command: list
    in_process: bool = True
    images: object = None
    note: str = ""
    skipped: str = ""
    extra: dict = field(default_factory=dict)
    mapped: object = None

    def convert_command(self, path):
        if self.in_process:
            return [*self.command, "convert", str(path)]
        return [*self.command, str(path)]

    def image_command(self, path, media):
        if self.images is None:
            return self.convert_command(path)
        return self.images(str(path), media)


def run(command, **options):
    subprocess.run(command, check=True, **options)


def capture(command, **options):
    return subprocess.run(
        command, check=True, capture_output=True, text=True, **options
    ).stdout.strip()


def hashes_apply():
    return (
        sys.platform.startswith("linux")
        and platform.machine() in ("x86_64", "AMD64")
        and sys.version_info[:2] == (3, 13)
    )


def pip_install(python, requirements, constraints):
    command = [str(python), "-m", "pip", "install", "--quiet", "-r", str(requirements)]
    if hashes_apply():
        command += ["-c", str(constraints)]
    run(command)


def prepare_pandoc():
    target = TOOLS_DIR / f"pandoc-{PANDOC_VERSION}" / "bin" / "pandoc"
    if target.exists():
        return target, ""
    reason = ""
    if sys.platform.startswith("linux") and platform.machine() in ("x86_64", "AMD64"):
        try:
            TOOLS_DIR.mkdir(exist_ok=True)
            archive = TOOLS_DIR / PANDOC_ARCHIVE
            with urllib.request.urlopen(PANDOC_URL, timeout=120) as response:
                archive.write_bytes(response.read())
            if hashlib.sha256(archive.read_bytes()).hexdigest() != PANDOC_SHA256:
                raise RuntimeError("checksum mismatch")
            with tarfile.open(archive) as tar:
                tar.extractall(TOOLS_DIR, filter="data")
            archive.unlink()
            return target, ""
        except Exception as error:
            reason = f"the pinned release could not be fetched ({error})"
    else:
        reason = "no pinned release binary for this platform"
    system = shutil.which("pandoc")
    if system is None:
        return None, f"{reason}, and no pandoc is installed"
    return Path(system), reason


def prepare_docling():
    try:
        if not PYTHON_DOCLING.exists():
            run([sys.executable, "-m", "venv", str(VENV_DOCLING)])
        pip_install(PYTHON_DOCLING, BENCH / "requirements-docling.txt", BENCH / "constraints-docling.txt")
        return ""
    except (subprocess.CalledProcessError, OSError) as error:
        return f"docling did not install ({error})"


def bootstrap():
    if not PYTHON.exists():
        run([sys.executable, "-m", "venv", str(VENV)])
    pip_install(PYTHON, BENCH / "requirements.txt", BENCH / "constraints.txt")
    if Path(sys.prefix).resolve() != VENV.resolve():
        os.execv(str(PYTHON), [str(PYTHON), *sys.argv])


def prepare(quality_only, memory_only):
    if not (BENCH / "node_modules").exists():
        run(["npm", "ci", "--no-audit", "--no-fund"], cwd=BENCH)
    run(["cargo", "build", "--release", "-p", "bench"], cwd=ROOT)
    if not quality_only and not memory_only:
        run([str(PYTHON), str(BENCH / "generate.py")])
    if not memory_only:
        run([str(PYTHON), str(BENCH / "quality.py"), "generate", str(QUALITY_INPUTS)])
    return prepare_pandoc(), prepare_docling()


def package_version(python, name):
    return capture(
        [str(python), "-c", f"import importlib.metadata as m; print(m.version('{name}'))"]
    )


def build_tools(pandoc, docling_problem):
    docxleaf = re.search(
        r'^version = "([^"]+)"', (ROOT / "crates/docxleaf/Cargo.toml").read_text(), re.M
    ).group(1)
    mammoth = json.loads((BENCH / "node_modules/mammoth/package.json").read_text())["version"]
    script = str(BENCH / "python_bench.py")

    def python_tool(name, package, python=PYTHON, keeps_images=True, **options):
        command = [str(python), script, name]
        images = (
            (lambda path, media: [*command, "convert-images", path, media])
            if keeps_images
            else None
        )
        return Tool(
            name, package_version(python, package), command, images=images, **options
        )

    tools = [
        Tool(
            "docxleaf",
            docxleaf,
            [str(RUST_BINARY)],
            images=lambda path, media: [str(RUST_BINARY), "convert", "--embed-images", path],
        ),
        Tool("mammoth.js", mammoth, ["node", str(BENCH / "mammoth_bench.js")]),
        python_tool("markitdown", "markitdown"),
    ]
    pandoc_path, pandoc_problem = pandoc
    if pandoc_path is not None:
        first = capture([str(pandoc_path), "--version"]).splitlines()[0]
        tools.append(
            Tool(
                "pandoc",
                first.split()[-1],
                [str(pandoc_path), "-f", "docx", "-t", "gfm"],
                in_process=False,
                images=lambda path, media: [
                    str(pandoc_path), "-f", "docx", "-t", "gfm", f"--extract-media={media}", path
                ],
                note=pandoc_problem,
            )
        )
    tools.append(
        python_tool(
            "python-docx",
            "python-docx",
            keeps_images=False,
            note="plain-text baseline written for this benchmark, not a converter",
        )
    )
    tools.append(python_tool("docx2python", "docx2python"))
    if docling_problem:
        skipped = Tool("docling", "", [], skipped=docling_problem)
        tools.append(skipped)
    else:
        tools.append(python_tool("docling", "docling", python=PYTHON_DOCLING))
    return tools


def timed(command, path, runs):
    return json.loads(
        capture([*command, "time", str(path), str(runs)], timeout=PROCESS_TIMEOUT)
    )


def runs_for(probe_ms):
    return max(MINIMUM_RUNS, math.ceil(TARGET_SECONDS * 1000 / max(probe_ms, 0.001)))


def measure_speed(tool, path):
    timed(tool.command, path, 1)
    probe = timed(tool.command, path, 1)["median_ms"]
    runs = runs_for(probe)
    return runs, timed(tool.command, path, runs)


PROBE_RUNS = 3
EXTENSION_PATTERNS = ("*.so", "*.so.*", "*.node")


def maps_of(pid):
    found = set()
    try:
        text = Path(f"/proc/{pid}/maps").read_text()
    except OSError:
        return found
    for line in text.splitlines():
        parts = line.split(None, 5)
        if len(parts) == 6 and parts[5].startswith("/") and not parts[5].endswith("(deleted)"):
            found.add(parts[5])
    return found


def extension_roots(command):
    roots = []
    executable = Path(command[0])
    for venv in (VENV, VENV_DOCLING):
        if venv in executable.parents:
            roots += list((venv / "lib").glob("python*/site-packages"))
    if executable.name.startswith("node"):
        roots.append(BENCH / "node_modules")
    return roots


def mapped_files(command):
    """List the files a tool maps, so each sample can start with them out of the page cache.

    The command runs PROBE_RUNS times while /proc/<pid>/maps is read in a loop, and the file
    backed mappings seen at any moment are collected: the executable, its interpreter, and the
    shared libraries it loads. The real path of the executable, and every extension module under
    the site-packages of its virtual environment or under node_modules, are added, because a
    short probe can miss one that is mapped late. The set is the same for every sample.
    """
    found = set()
    executable = shutil.which(command[0])
    if executable is not None:
        found.update({executable, os.path.realpath(executable)})
    for _ in range(PROBE_RUNS):
        child = subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        while child.poll() is None:
            found |= maps_of(child.pid)
        child.wait()
    for root in extension_roots(command):
        for pattern in EXTENSION_PATTERNS:
            found.update(str(path) for path in root.rglob(pattern))
    return sorted(path for path in found if os.path.isfile(path))


def evict(paths):
    if not hasattr(os, "posix_fadvise"):
        return
    for path in paths:
        try:
            descriptor = os.open(path, os.O_RDONLY)
        except OSError:
            continue
        try:
            os.posix_fadvise(descriptor, 0, 0, os.POSIX_FADV_DONTNEED)
        finally:
            os.close(descriptor)


def tool_files(tool):
    if tool.mapped is None:
        tool.mapped = mapped_files(tool.convert_command(INPUTS / "small.docx"))
    return tool.mapped


def launched_peak_rss_mib(command, files):
    evict([*files, *maps_of("self")])
    output = capture([sys.executable, "-S", "-E", str(SPAWN), *command], timeout=PROCESS_TIMEOUT)
    return json.loads(output.splitlines()[-1])["peak_rss_kib"] / 1024


def reported_peak_rss_mib(command, files):
    evict(files)
    child = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    output = child.stdout.read()
    _, status, usage = os.wait4(child.pid, 0)
    child.stdout.close()
    if os.waitstatus_to_exitcode(status) != 0:
        raise RuntimeError(f"{command} failed")
    for line in output.splitlines():
        if line.startswith("{"):
            reported = json.loads(line).get("peak_rss_kib")
            if reported is not None:
                return reported / 1024
    scale = 1 if sys.platform == "darwin" else 1024
    return usage.ru_maxrss * scale / 1024 / 1024


@dataclass
class Peak:
    median: float
    low: float
    high: float

    def full(self):
        return f"{self.median:.1f} ({self.low:.1f} to {self.high:.1f})"


def peak_rss_mib(command, reports_itself, files):
    measure = reported_peak_rss_mib if reports_itself else launched_peak_rss_mib
    samples = [measure(command, files) for _ in range(MEMORY_SAMPLES)]
    return Peak(statistics.median(samples), min(samples), max(samples))


def launcher_floor_mib():
    true = shutil.which("true")
    if true is None:
        return 0.0
    files = [*mapped_files([true]), *maps_of("self")]
    return peak_rss_mib([true], False, files).median


def whole_process(tool, path):
    command = tool.convert_command(path)
    subprocess.run(command, check=True, capture_output=True, timeout=PROCESS_TIMEOUT)
    samples = []
    output_bytes = 0
    for _ in range(WHOLE_PROCESS_RUNS):
        start = time.perf_counter()
        output = subprocess.run(
            command, check=True, capture_output=True, timeout=PROCESS_TIMEOUT
        ).stdout
        samples.append((time.perf_counter() - start) * 1000)
        output_bytes = len(output)
    return statistics.median(samples), output_bytes


def cpu_model():
    cpuinfo = Path("/proc/cpuinfo")
    if cpuinfo.exists():
        for line in cpuinfo.read_text().splitlines():
            if line.startswith("model name"):
                return line.split(":", 1)[1].strip()
    try:
        return capture(["sysctl", "-n", "machdep.cpu.brand_string"])
    except (OSError, subprocess.CalledProcessError):
        return platform.processor() or "unknown"


def machine_header(tools):
    lines = [
        "# Benchmark results",
        "",
        f"- Date: {datetime.datetime.now(datetime.timezone.utc):%Y-%m-%d}",
        f"- CPU: {cpu_model()}",
        f"- Cores: {os.cpu_count()}",
        f"- OS: {platform.system()} {platform.release()} ({platform.machine()})",
        f"- rustc: {capture(['rustc', '--version'])}",
        f"- node: {capture(['node', '--version'])}",
        f"- python: {platform.python_version()}",
        "- python packages: "
        + (
            "installed with the hash-checked pins in `bench/constraints.txt` and "
            "`bench/constraints-docling.txt`"
            if hashes_apply()
            else "not hash-checked, because the pins were recorded on Linux x86_64 with Python 3.13"
        ),
        "- docling models: none. The DOCX backend loads no model, and a conversion with "
        "`HF_HUB_OFFLINE=1` and an empty Hugging Face home succeeds without opening a network "
        "connection, so there is no model revision to record",
        "",
        "Tool versions:",
        "",
    ]
    for tool in tools:
        if tool.skipped:
            lines.append(f"- {tool.name}: skipped, {tool.skipped}")
        else:
            suffix = f" ({tool.note})" if tool.note else ""
            lines.append(f"- {tool.name} {tool.version}{suffix}")
    return [*lines, ""]


NOT_COMPARABLE = "n/a (whole process only)"


def format_speed(median, baseline):
    if median == baseline:
        return "1.0 x (baseline)"
    ratio = median / baseline
    return f"{ratio:.1f} x slower" if ratio >= 1 else f"{1 / ratio:.1f} x faster"


def input_section(name, path, tools):
    rows = []
    for tool in tools:
        speed = measure_speed(tool, path) if tool.in_process else None
        command = [*tool.command, "once", str(path)] if tool.in_process else [*tool.command, str(path)]
        rss = peak_rss_mib(command, tool.in_process, tool_files(tool))
        whole, whole_bytes = whole_process(tool, path)
        rows.append((tool, speed, rss, whole, whole_bytes))
        print(f"{name} {tool.name}: {whole:.0f} ms whole process", file=sys.stderr)
    baseline = rows[0][1][1]["median_ms"]
    baseline_whole = rows[0][3]
    lines = [
        f"## {name}.docx ({path.stat().st_size / 1024:.0f} KiB)",
        "",
        "| Tool | Version | In-process median ms | Speed vs docxleaf | Min ms | Runs "
        f"| Whole process median ms ({WHOLE_PROCESS_RUNS} runs) | Whole process vs docxleaf "
        "| Peak RSS MiB | Output KiB |",
        "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    for tool, speed, rss, whole, whole_bytes in rows:
        if speed is None:
            cells = [NOT_COMPARABLE, NOT_COMPARABLE, "n/a", "n/a"]
            output_bytes = whole_bytes
        else:
            runs, result = speed
            cells = [
                f"{result['median_ms']:.1f}",
                format_speed(result["median_ms"], baseline),
                f"{result['min_ms']:.1f}",
                str(runs),
            ]
            output_bytes = result["output_bytes"]
        lines.append(
            f"| {tool.name} | {tool.version} | {cells[0]} | {cells[1]} | {cells[2]} | {cells[3]} "
            f"| {whole:.0f} | {format_speed(whole, baseline_whole)} "
            f"| {rss.full()} | {output_bytes / 1024:.1f} |"
        )
    return [*lines, ""]


def baseline_section(tools, floor):
    lines = [
        "## Runtime start without converting",
        "",
        "Peak RSS of a process that starts the runtime and loads the library, then exits. "
        "For pandoc it is `pandoc --version`. A value marked `at most` is at the launcher "
        "floor, so the real peak is that or lower.",
        "",
        "| Tool | Peak RSS MiB |",
        "| --- | ---: |",
    ]
    for tool in tools:
        command = [*tool.command, "noop"] if tool.in_process else [tool.command[0], "--version"]
        value = peak_rss_mib(command, tool.in_process, tool_files(tool))
        at_floor = not tool.in_process and value.median <= floor * 1.02
        shown = f"at most {floor:.1f}" if at_floor else value.full()
        lines.append(f"| {tool.name} | {shown} |")
    return [*lines, ""]


def launcher_check(tools, floor):
    lines = [
        "## Pandoc memory method check",
        "",
        "Pandoc cannot report its own peak, so its memory comes from a small launcher, "
        "`bench/spawn.py`, that starts the process and reads the child's `ru_maxrss` from "
        "`wait4`. Every other tool reports its own `VmHWM`. To check the launcher, each tool "
        "below is measured both ways on `small.docx`, and the two should agree once the "
        "launcher floor is allowed for.",
        "",
        f"The launcher floor, the peak it reports for `true`, is {floor:.1f} MiB.",
        "",
        "Docling differs by about 80 MiB. Its own peak is read just before it exits, and the "
        "launcher's value is higher because the process's resident set grows during interpreter "
        "shutdown, after the report. Checked on `small.docx`, with the same command each way. "
        "A run that ends with `os._exit(0)`, which skips shutdown, reports the same peak "
        "through `wait4` as it reports itself, and a normal exit adds about 114 MiB. Docling "
        "does start child processes, but they do not explain the gap. `strace -f` shows two, "
        "`ldconfig -p` and `uname -p`, both started with `vfork` and `exec` during import, "
        "with 3 ms of user CPU between them, and a run that skips shutdown shows them adding nothing. "
        "It uses 10 threads at most, which belong to the one process and are already in its "
        "own peak. The cause of the growth at shutdown was not investigated. The launcher "
        "value includes that growth, and the self-reported one does not.",
        "",
        "| Tool | Self-reported MiB | Through the launcher MiB |",
        "| --- | ---: | ---: |",
    ]
    path = INPUTS / "small.docx"
    for tool in tools:
        if not tool.in_process or tool.name not in ("mammoth.js", "markitdown", "docling"):
            continue
        command = [*tool.command, "once", str(path)]
        own = peak_rss_mib(command, True, tool_files(tool))
        launched = peak_rss_mib(command, False, tool_files(tool))
        lines.append(f"| {tool.name} | {own.full()} | {launched.full()} |")
    return [*lines, ""]


def run_in(command, cwd):
    result = subprocess.run(command, capture_output=True, timeout=PROCESS_TIMEOUT, cwd=cwd)
    return result.stdout.decode("utf-8", errors="replace"), result.returncode == 0


def cell(passed, total):
    if passed == total:
        return "pass"
    if passed == 0 or total == 1:
        return "fail"
    return f"fail ({passed}/{total})"


def quality_section(tools):
    results = {}
    broken = []
    for tool in tools:
        docs = {}
        folder = WORK / "quality" / tool.name
        for feature in quality.FEATURES:
            name = quality.slug(feature.name)
            path = QUALITY_INPUTS / f"{name}.docx"
            folder.mkdir(parents=True, exist_ok=True)
            media = f"{name}-media"
            if feature.keeps_images:
                if (folder / media).exists():
                    shutil.rmtree(folder / media)
                command = tool.image_command(path, media)
            else:
                command = tool.convert_command(path)
            markdown, ok = run_in(command, folder)
            if not ok:
                broken.append((tool.name, feature.name))
            (folder / f"{name}.md").write_text(markdown)
            docs[feature.name] = quality.Doc(
                markdown, base=folder if feature.keeps_images else None,
                media=folder / media if feature.keeps_images else None,
            )
        results[tool.name] = quality.score(docs)
        print(f"quality {tool.name} done", file=sys.stderr)
    names = [tool.name for tool in tools]
    matrix = [
        "## Output quality",
        "",
        "Each tool's Markdown is parsed with markdown-it-py (CommonMark with tables, "
        "strikethrough, footnotes, and HTML on), and the checks read the parsed tree. "
        "Pass means every check for the feature passed. A fail with a count shows how many "
        "of the feature's checks passed. The origin column names the list a feature came from.",
        "",
        "| Feature | Origin | " + " | ".join(names) + " |",
        "| --- | --- | " + " | ".join("---" for _ in names) + " |",
    ]
    own = [f for f in quality.FEATURES if f.origin == quality.FEATURES[0].origin]
    totals = {name: 0 for name in names}
    own_totals = {name: 0 for name in names}
    for feature in quality.FEATURES:
        cells = []
        for name in names:
            checks = results[name][feature.name]
            passed = sum(1 for _, ok in checks if ok)
            totals[name] += passed == len(checks)
            own_totals[name] += passed == len(checks) and feature in own
            cells.append(cell(passed, len(checks)))
        matrix.append(f"| {feature.name} | {feature.origin} | " + " | ".join(cells) + " |")
    other = len(quality.FEATURES) - len(own)
    matrix.append(
        f"| **Docxleaf's own list** | | "
        + " | ".join(f"**{own_totals[name]} of {len(own)}**" for name in names)
        + " |"
    )
    matrix.append(
        "| **Other tools' lists and the specification** | | "
        + " | ".join(f"**{totals[name] - own_totals[name]} of {other}**" for name in names)
        + " |"
    )
    matrix.append(
        "| **All features** | | "
        + " | ".join(f"**{totals[name]} of {len(quality.FEATURES)}**" for name in names)
        + " |"
    )
    detail = [
        "",
        "### Every check",
        "",
        "| Feature | Check | " + " | ".join(names) + " |",
        "| --- | --- | " + " | ".join("---" for _ in names) + " |",
    ]
    for feature in quality.FEATURES:
        for index, (label, _) in enumerate(feature.checks):
            marks = ["pass" if results[name][feature.name][index][1] else "fail" for name in names]
            detail.append(f"| {feature.name} | {label} | " + " | ".join(marks) + " |")
    if broken:
        detail += ["", "Conversions that exited with an error:", ""]
        detail += [f"- {tool} on {feature}" for tool, feature in broken]
    return [*matrix, *detail, ""]


def caveats(tools):
    lines = [
        "## Caveats",
        "",
        "- Pandoc has no in-process loop, so its in-process cells are not shown. Its one speed "
        f"figure is the whole process median of {WHOLE_PROCESS_RUNS} runs after one untimed run. "
        "The whole process column runs every tool the same way, one fresh process that reads the "
        "file, converts once, and writes the Markdown to a pipe, and it is the like-for-like "
        "column.",
        "- Pandoc's peak memory is the `ru_maxrss` that a small launcher reads from `wait4` "
        "after starting it, because pandoc cannot report its own. The launcher is a Python "
        "process, and its own peak is a floor under every value it reports.",
        "- A process's peak counts the mapped pages of its executable and libraries, and how "
        "many are mapped depends on how those files sit in the page cache: right after a long "
        "sequential read, pandoc's 160 MiB binary reads about 50 MiB higher on every input. Every "
        "tool therefore starts from the same page-cache state. Before every memory sample the "
        "files the tool maps are dropped from the page cache: its executable and interpreter, "
        "its shared libraries, and the extension modules in its site-packages or node_modules. "
        "The set comes from reading `/proc/<pid>/maps` while the tool runs a probe conversion.",
        f"- Memory is the median of {MEMORY_SAMPLES} processes, and the range beside it is the "
        "minimum and maximum of those processes.",
        "- Docling's launcher peak is about 80 MiB above its own report, because its resident "
        "set grows during interpreter shutdown. See the method check above.",
        "- The python-docx row is a plain-text reader written for this benchmark. It is a "
        "baseline for the cost of parsing the file, not a converter.",
        "- docx2python is used with its own text output, which is plain text.",
        "- markitdown converts DOCX through mammoth for Python internally.",
        "- mammoth.js marks its Markdown output as deprecated and recommends its HTML output.",
        "- The tools keep different things, so output sizes differ.",
        "- Quality checks parse what each tool writes with default options and accept any valid "
        "Markdown or HTML for a feature. The one exception is the embedded image feature, "
        "which runs each tool with its own documented way of keeping pictures. Tracked changes "
        "are scored as accepted, so inserted text must be present and deleted text absent.",
    ]
    for tool in tools:
        if tool.skipped:
            lines.append(f"- {tool.name} was skipped: {tool.skipped}.")
    return [*lines, ""]


def replace_section(text, title, lines):
    head = f"## {title}\n"
    start = text.index(head)
    end = text.find("\n## ", start + 1)
    end = len(text) if end == -1 else end + 1
    return text[:start] + "\n".join(lines) + "\n" + text[end:]


def patch_memory_cells(text, name, tools, path):
    head = f"## {name}.docx ("
    start = text.index(head)
    end = text.find("\n## ", start + 1)
    end = len(text) if end == -1 else end
    rows = text[start:end].split("\n")
    for tool in tools:
        command = [*tool.command, "once", str(path)] if tool.in_process else [*tool.command, str(path)]
        rss = peak_rss_mib(command, tool.in_process, tool_files(tool))
        for index, row in enumerate(rows):
            if row.startswith(f"| {tool.name} | {tool.version} |"):
                cells = row.split(" | ")
                cells[-2] = rss.full()
                rows[index] = " | ".join(cells)
        print(f"{name} {tool.name}: {rss.full()} MiB", file=sys.stderr)
    return text[:start] + "\n".join(rows) + text[end:]


def rewrite_memory(tools, active):
    text = RESULTS.read_text()
    for name in INPUT_NAMES:
        text = patch_memory_cells(text, name, active, INPUTS / f"{name}.docx")
    floor = launcher_floor_mib()
    text = replace_section(text, "Runtime start without converting", baseline_section(active, floor))
    text = replace_section(text, "Pandoc memory method check", launcher_check(active, floor))
    text = replace_section(text, "Caveats", caveats(tools))
    RESULTS.write_text(text)
    print(text)


def main(quality_only, memory_only):
    pandoc, docling_problem = prepare(quality_only, memory_only)
    tools = build_tools(pandoc, docling_problem)
    active = [tool for tool in tools if not tool.skipped]
    if memory_only:
        rewrite_memory(tools, active)
        return
    problems = quality.selftest()
    if problems:
        sys.exit("quality checks failed their self-test:\n" + "\n".join(problems))
    lines = machine_header(tools)
    if not quality_only:
        for name in INPUT_NAMES:
            lines += input_section(name, INPUTS / f"{name}.docx", active)
        floor = launcher_floor_mib()
        lines += baseline_section(active, floor)
        lines += launcher_check(active, floor)
    lines += quality_section(active)
    lines += caveats(tools)
    text = "\n".join(lines)
    print(text)
    if quality_only:
        QUALITY_ONLY_RESULTS.parent.mkdir(exist_ok=True)
        QUALITY_ONLY_RESULTS.write_text(text)
    else:
        RESULTS.write_text(text)


if __name__ == "__main__":
    if shutil.which("node") is None or shutil.which("npm") is None:
        sys.exit("node and npm are required")
    bootstrap()
    import quality

    main("--quality-only" in sys.argv[1:], "--memory-only" in sys.argv[1:])
