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

import quality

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
RUST_BINARY = ROOT / "target" / "release" / "docxleaf-bench"
PANDOC_VERSION = "3.8.2"
PANDOC_ARCHIVE = f"pandoc-{PANDOC_VERSION}-linux-amd64.tar.gz"
PANDOC_URL = f"https://github.com/jgm/pandoc/releases/download/{PANDOC_VERSION}/{PANDOC_ARCHIVE}"
PANDOC_SHA256 = "3252c5fd8234925f46973f4f17f852ccda64777a0c631d5735861c7eb4d69132"
TARGET_SECONDS = 2.0
MINIMUM_RUNS = 5
MEMORY_SAMPLES = 3
COLD_SAMPLES = 3
PROCESS_TIMEOUT = 1800
INPUT_NAMES = ["small", "report", "tables"]


@dataclass
class Tool:
    name: str
    version: str
    command: list
    in_process: bool = True
    note: str = ""
    skipped: str = ""
    extra: dict = field(default_factory=dict)

    def convert_command(self, path):
        if self.in_process:
            return [*self.command, "convert", str(path)]
        return [*self.command, str(path)]


def run(command, **options):
    subprocess.run(command, check=True, **options)


def capture(command, **options):
    return subprocess.run(
        command, check=True, capture_output=True, text=True, **options
    ).stdout.strip()


def pip_install(python, requirements):
    run([str(python), "-m", "pip", "install", "--quiet", "-r", str(requirements)])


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
        pip_install(PYTHON_DOCLING, BENCH / "requirements-docling.txt")
        return ""
    except (subprocess.CalledProcessError, OSError) as error:
        return f"docling did not install ({error})"


def prepare():
    if not PYTHON.exists():
        run([sys.executable, "-m", "venv", str(VENV)])
    pip_install(PYTHON, BENCH / "requirements.txt")
    if not (BENCH / "node_modules").exists():
        run(["npm", "ci", "--no-audit", "--no-fund"], cwd=BENCH)
    run(["cargo", "build", "--release", "-p", "bench"], cwd=ROOT)
    run([str(PYTHON), str(BENCH / "generate.py")])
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

    def python_tool(name, package, python=PYTHON, **options):
        return Tool(
            name,
            package_version(python, package),
            [str(python), script, name],
            **options,
        )

    tools = [
        Tool("docxleaf", docxleaf, [str(RUST_BINARY)]),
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
                note=pandoc_problem,
            )
        )
    tools.append(
        python_tool(
            "python-docx",
            "python-docx",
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


def spread(millis, output_bytes):
    millis = sorted(millis)
    return {
        "median_ms": statistics.median(millis),
        "min_ms": millis[0],
        "output_bytes": output_bytes,
    }


def whole_process_runs(command, path, runs):
    millis = []
    output_bytes = 0
    for _ in range(runs):
        start = time.perf_counter()
        output = subprocess.run(
            [*command, str(path)], check=True, capture_output=True, timeout=PROCESS_TIMEOUT
        ).stdout
        millis.append((time.perf_counter() - start) * 1000)
        output_bytes = len(output)
    return spread(millis, output_bytes)


def runs_for(probe_ms):
    return max(MINIMUM_RUNS, math.ceil(TARGET_SECONDS * 1000 / max(probe_ms, 0.001)))


def measure_speed(tool, path):
    if tool.in_process:
        timed(tool.command, path, 1)
        probe = timed(tool.command, path, 1)["median_ms"]
        runs = runs_for(probe)
        return runs, timed(tool.command, path, runs)
    whole_process_runs(tool.command, path, 1)
    probe = whole_process_runs(tool.command, path, 1)["median_ms"]
    runs = runs_for(probe)
    return runs, whole_process_runs(tool.command, path, runs)


def status_peak_kib(pid):
    try:
        with open(f"/proc/{pid}/status") as status:
            for line in status:
                if line.startswith("VmHWM:"):
                    return int(line.split()[1])
    except OSError:
        pass
    return None


def sampled_peak_rss_mib(command):
    child = subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    peak = 0
    while child.poll() is None:
        sample = status_peak_kib(child.pid)
        if sample is not None:
            peak = max(peak, sample)
    if child.returncode != 0:
        raise RuntimeError(f"{command} failed")
    return peak / 1024


def reported_peak_rss_mib(command):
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


def median_peak_rss_mib(command, reports_itself):
    if reports_itself or not Path("/proc/self/status").exists():
        measure = reported_peak_rss_mib
    else:
        measure = sampled_peak_rss_mib
    return statistics.median(measure(command) for _ in range(MEMORY_SAMPLES))


def whole_process_ms(tool, path):
    command = [*tool.command, "once", str(path)] if tool.in_process else [*tool.command, str(path)]
    samples = []
    for _ in range(COLD_SAMPLES):
        start = time.perf_counter()
        subprocess.run(command, check=True, capture_output=True, timeout=PROCESS_TIMEOUT)
        samples.append((time.perf_counter() - start) * 1000)
    return statistics.median(samples)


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


def format_speed(median, baseline):
    if median == baseline:
        return "1.0 x (baseline)"
    ratio = median / baseline
    return f"{ratio:.1f} x slower" if ratio >= 1 else f"{1 / ratio:.1f} x faster"


def input_section(name, path, tools):
    rows = []
    for tool in tools:
        runs, result = measure_speed(tool, path)
        command = [*tool.command, "once", str(path)] if tool.in_process else [*tool.command, str(path)]
        rss = median_peak_rss_mib(command, tool.in_process)
        whole = whole_process_ms(tool, path)
        rows.append((tool, runs, result, rss, whole))
        print(f"{name} {tool.name}: {result['median_ms']:.1f} ms over {runs} runs", file=sys.stderr)
    baseline = rows[0][2]["median_ms"]
    lines = [
        f"## {name}.docx ({path.stat().st_size / 1024:.0f} KiB)",
        "",
        "| Tool | Version | Timing | Median ms | Speed vs docxleaf | Min ms | Runs "
        "| Whole process ms | Peak RSS MiB | Output KiB |",
        "| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    for tool, runs, result, rss, whole in rows:
        timing = "in process" if tool.in_process else "whole process"
        lines.append(
            f"| {tool.name} | {tool.version} | {timing} | {result['median_ms']:.1f} "
            f"| {format_speed(result['median_ms'], baseline)} | {result['min_ms']:.1f} "
            f"| {runs} | {whole:.0f} | {rss:.1f} | {result['output_bytes'] / 1024:.1f} |"
        )
    return [*lines, ""]


def baseline_section(tools):
    lines = [
        "## Runtime start without converting",
        "",
        "Peak RSS of a process that starts the runtime and loads the library, then exits. "
        "For pandoc it is `pandoc --version`.",
        "",
        "| Tool | Peak RSS MiB |",
        "| --- | ---: |",
    ]
    for tool in tools:
        command = [*tool.command, "noop"] if tool.in_process else [tool.command[0], "--version"]
        lines.append(f"| {tool.name} | {median_peak_rss_mib(command, tool.in_process):.1f} |")
    return [*lines, ""]


def convert_markdown(tool, path):
    result = subprocess.run(
        tool.convert_command(path), capture_output=True, timeout=PROCESS_TIMEOUT
    )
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
        outputs = {}
        for feature in quality.FEATURES:
            path = QUALITY_INPUTS / f"{quality.slug(feature.name)}.docx"
            markdown, ok = convert_markdown(tool, path)
            if not ok:
                broken.append((tool.name, feature.name))
            outputs[feature.name] = markdown
            saved = WORK / "quality" / tool.name / f"{quality.slug(feature.name)}.md"
            saved.parent.mkdir(parents=True, exist_ok=True)
            saved.write_text(markdown)
        results[tool.name] = quality.score(outputs)
        print(f"quality {tool.name} done", file=sys.stderr)
    names = [tool.name for tool in tools]
    matrix = [
        "## Output quality",
        "",
        f"Pass means every check for the feature passed on that tool's Markdown. "
        f"A fail with a count shows how many of the feature's checks passed.",
        "",
        "| Feature | " + " | ".join(names) + " |",
        "| --- | " + " | ".join("---" for _ in names) + " |",
    ]
    totals = {name: 0 for name in names}
    for feature in quality.FEATURES:
        cells = []
        for name in names:
            checks = results[name][feature.name]
            passed = sum(1 for _, ok in checks if ok)
            totals[name] += passed == len(checks)
            cells.append(cell(passed, len(checks)))
        matrix.append(f"| {feature.name} | " + " | ".join(cells) + " |")
    matrix.append(
        "| **Features passed** | "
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
        "- Pandoc has no in-process loop, so its speed is whole-process wall time of "
        "`pandoc -f docx -t gfm`, with process start, file read, and output write included. "
        "Every table also lists whole-process time for the other tools, one conversion per fresh process.",
        "- Pandoc's peak memory is the largest `VmHWM` read from `/proc` while the process "
        "runs, sampled as fast as possible, because it cannot report its own.",
        "- The python-docx row is a plain-text reader written for this benchmark. It is a "
        "baseline for the cost of parsing the file, not a converter.",
        "- docx2python is used with its own text output, which is plain text.",
        "- markitdown converts DOCX through mammoth for Python internally.",
        "- mammoth.js marks its Markdown output as deprecated and recommends its HTML output.",
        "- The tools keep different things, so output sizes differ.",
        "- Quality checks score what each tool writes by default and accept any valid Markdown "
        "for a feature. Tracked changes are scored as accepted, so inserted text must be "
        "present and deleted text absent.",
    ]
    for tool in tools:
        if tool.skipped:
            lines.append(f"- {tool.name} was skipped: {tool.skipped}.")
    return [*lines, ""]


def main():
    pandoc, docling_problem = prepare()
    tools = build_tools(pandoc, docling_problem)
    active = [tool for tool in tools if not tool.skipped]
    problems = quality.selftest()
    if problems:
        sys.exit("quality checks failed their self-test:\n" + "\n".join(problems))
    lines = machine_header(tools)
    for name in INPUT_NAMES:
        lines += input_section(name, INPUTS / f"{name}.docx", active)
    lines += baseline_section(active)
    lines += quality_section(active)
    lines += caveats(tools)
    text = "\n".join(lines)
    print(text)
    RESULTS.write_text(text)


if __name__ == "__main__":
    if shutil.which("node") is None or shutil.which("npm") is None:
        sys.exit("node and npm are required")
    main()
