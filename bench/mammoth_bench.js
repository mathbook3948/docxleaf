const fs = require("fs");
const mammoth = require("mammoth");

const [mode, file, runsArg] = process.argv.slice(2);

async function markdown(buffer) {
  return (await mammoth.convertToMarkdown({ buffer })).value;
}

async function convert(buffer) {
  return Buffer.byteLength(await markdown(buffer));
}

function median(sorted) {
  const middle = sorted.length >> 1;
  return sorted.length % 2 ? sorted[middle] : (sorted[middle - 1] + sorted[middle]) / 2;
}

function peak() {
  try {
    const match = /^VmHWM:\s+(\d+) kB$/m.exec(fs.readFileSync("/proc/self/status", "utf8"));
    if (match) console.log(JSON.stringify({ peak_rss_kib: Number(match[1]) }));
  } catch {}
}

async function main() {
  if (mode === "noop") return peak();
  const buffer = fs.readFileSync(file);
  if (mode === "convert") {
    process.stdout.write(await markdown(buffer));
  } else if (mode === "once") {
    await convert(buffer);
    peak();
  } else if (mode === "time") {
    const runs = Number(runsArg);
    const millis = [];
    let outputBytes = 0;
    await convert(buffer);
    for (let i = 0; i < runs; i++) {
      const start = process.hrtime.bigint();
      outputBytes = await convert(buffer);
      millis.push(Number(process.hrtime.bigint() - start) / 1e6);
    }
    millis.sort((a, b) => a - b);
    console.log(
      JSON.stringify({
        median_ms: Number(median(millis).toFixed(3)),
        min_ms: Number(millis[0].toFixed(3)),
        output_bytes: outputBytes,
      }),
    );
  } else {
    console.error("usage: mammoth_bench.js time <file.docx> <runs> | once <file.docx> | convert <file.docx> | noop");
    process.exit(2);
  }
}

main();
