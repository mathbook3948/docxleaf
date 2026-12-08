import datetime
import json
import math
import os
import platform
import re
import shutil
import statistics
import subprocess
import sys
from pathlib import Path

BENCH = Path(__file__).resolve().parent
ROOT = BENCH.parent
VENV = BENCH / ".venv"
INPUTS = BENCH / "inputs"
RESULTS = BENCH / "results.md"
BIN = "Scripts" if os.name == "nt" else "bin"
PYTHON = VENV / BIN / "python"
RUST_BINARY = ROOT / "target" / "release" / "docxleaf-bench"
TARGET_SECONDS = 2.0
MINIMUM_RUNS = 5
MEMORY_SAMPLES = 3
INPUT_NAMES = ["small", "report", "tables"]


def run(command, **options):
    subprocess.run(command, check=True, **options)


def capture(command, **options):
    return subprocess.run(
        command, check=True, capture_output=True, text=True, **options
    ).stdout.strip()


def prepare():
    if not PYTHON.exists():
        run([sys.executable, "-m", "venv", str(VENV)])
        run([str(PYTHON), "-m", "pip", "install", "--quiet", "-r", str(BENCH / "requirements.txt")])
    if not (BENCH / "node_modules").exists():
        run(["npm", "ci", "--no-audit", "--no-fund"], cwd=BENCH)
    run(["cargo", "build", "--release", "-p", "bench"], cwd=ROOT)
    run([str(PYTHON), str(BENCH / "generate.py")])


def tools():
    return [
        ("docxleaf", [str(RUST_BINARY)]),
        ("mammoth.js", ["node", str(BENCH / "mammoth_bench.js")]),
        ("markitdown", [str(PYTHON), str(BENCH / "markitdown_bench.py")]),
    ]


def versions():
    docxleaf = re.search(
        r'^version = "([^"]+)"', (ROOT / "crates/docxleaf/Cargo.toml").read_text(), re.M
    ).group(1)
    mammoth = json.loads((BENCH / "node_modules/mammoth/package.json").read_text())["version"]
    markitdown = capture(
        [str(PYTHON), "-c", "import importlib.metadata as m; print(m.version('markitdown'))"]
    )
    return {"docxleaf": docxleaf, "mammoth.js": mammoth, "markitdown": markitdown}


def timed(command, path, runs):
    return json.loads(capture([*command, "time", str(path), str(runs)]))


def measure_speed(command, path):
    timed(command, path, 1)
    probe = timed(command, path, 1)["median_ms"]
    runs = max(MINIMUM_RUNS, math.ceil(TARGET_SECONDS * 1000 / max(probe, 0.001)))
    return runs, timed(command, path, runs)


def peak_rss_mib(command):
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


def median_peak_rss_mib(command):
    return statistics.median(peak_rss_mib(command) for _ in range(MEMORY_SAMPLES))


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


def machine_header():
    return [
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
    ]


def format_speed(median, baseline):
    if median == baseline:
        return "1.0 x (baseline)"
    return f"{median / baseline:.1f} x slower"


def input_section(name, path, versions_by_tool):
    rows = []
    for tool, command in tools():
        runs, result = measure_speed(command, path)
        rss = median_peak_rss_mib([*command, "once", str(path)])
        rows.append((tool, runs, result, rss))
        print(f"{name} {tool}: {result['median_ms']} ms over {runs} runs", file=sys.stderr)
    baseline = rows[0][2]["median_ms"]
    lines = [
        f"## {name}.docx ({path.stat().st_size / 1024:.0f} KiB)",
        "",
        "| Tool | Version | Median ms | Speed vs docxleaf | Min ms | Runs | Peak RSS MiB | Output KiB |",
        "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    for tool, runs, result, rss in rows:
        lines.append(
            f"| {tool} | {versions_by_tool[tool]} | {result['median_ms']:.1f} "
            f"| {format_speed(result['median_ms'], baseline)} | {result['min_ms']:.1f} "
            f"| {runs} | {rss:.1f} | {result['output_bytes'] / 1024:.1f} |"
        )
    return [*lines, ""]


def baseline_section():
    commands = {
        "docxleaf": [str(RUST_BINARY), "noop"],
        "mammoth.js": ["node", str(BENCH / "mammoth_bench.js"), "noop"],
        "markitdown": [str(PYTHON), str(BENCH / "markitdown_bench.py"), "noop"],
    }
    lines = [
        "## Runtime start without converting",
        "",
        "Peak RSS of a process that starts the runtime and loads the library, then exits.",
        "",
        "| Tool | Peak RSS MiB |",
        "| --- | ---: |",
    ]
    for tool, command in commands.items():
        lines.append(f"| {tool} | {median_peak_rss_mib(command):.1f} |")
    return [*lines, ""]


def main():
    prepare()
    versions_by_tool = versions()
    lines = machine_header()
    for name in INPUT_NAMES:
        lines += input_section(name, INPUTS / f"{name}.docx", versions_by_tool)
    lines += baseline_section()
    text = "\n".join(lines)
    print(text)
    RESULTS.write_text(text)


if __name__ == "__main__":
    if shutil.which("node") is None or shutil.which("npm") is None:
        sys.exit("node and npm are required")
    main()
