# Benchmark results

- Date: 2026-12-08
- CPU: Intel(R) Xeon(R) Processor @ 2.30GHz
- Cores: 4
- OS: Linux 6.18.44-fc-v1300 (x86_64)
- rustc: rustc 1.100.0 (0ef1bc386 2026-11-09)
- node: v22.23.5
- python: 3.13.18

## small.docx (36 KiB)

| Tool | Version | Median ms | Speed vs docxleaf | Min ms | Runs | Peak RSS MiB | Output KiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| docxleaf | 0.0.1 | 5.8 | 1.0 x (baseline) | 5.6 | 259 | 6.9 | 1.4 |
| mammoth.js | 1.13.1 | 54.7 | 9.4 x slower | 38.2 | 14 | 77.2 | 1.3 |
| markitdown | 0.1.10 | 164.5 | 28.3 x slower | 98.8 | 15 | 121.9 | 1.4 |

## report.docx (189 KiB)

| Tool | Version | Median ms | Speed vs docxleaf | Min ms | Runs | Peak RSS MiB | Output KiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| docxleaf | 0.0.1 | 61.6 | 1.0 x (baseline) | 58.9 | 19 | 36.7 | 588.8 |
| mammoth.js | 1.13.1 | 475.8 | 7.7 x slower | 435.5 | 5 | 243.6 | 577.2 |
| markitdown | 0.1.10 | 3472.2 | 56.4 x slower | 3324.7 | 5 | 187.3 | 583.4 |

## tables.docx (253 KiB)

| Tool | Version | Median ms | Speed vs docxleaf | Min ms | Runs | Peak RSS MiB | Output KiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| docxleaf | 0.0.1 | 213.3 | 1.0 x (baseline) | 210.1 | 6 | 137.8 | 786.2 |
| mammoth.js | 1.13.1 | 2219.0 | 10.4 x slower | 1976.9 | 5 | 741.9 | 717.8 |
| markitdown | 0.1.10 | 14469.5 | 67.8 x slower | 13954.2 | 5 | 406.0 | 791.3 |

## Runtime start without converting

Peak RSS of a process that starts the runtime and loads the library, then exits.

| Tool | Peak RSS MiB |
| --- | ---: |
| docxleaf | 2.2 |
| mammoth.js | 48.4 |
| markitdown | 82.8 |
