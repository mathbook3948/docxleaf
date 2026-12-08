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
| docxleaf | 0.0.1 | 8.3 | 1.0 x (baseline) | 8.0 | 186 | 15.4 | 1.4 |
| mammoth.js | 1.13.1 | 58.2 | 7.0 x slower | 46.2 | 18 | 77.6 | 1.3 |
| markitdown | 0.1.10 | 175.5 | 21.2 x slower | 162.0 | 13 | 121.7 | 1.4 |

## report.docx (189 KiB)

| Tool | Version | Median ms | Speed vs docxleaf | Min ms | Runs | Peak RSS MiB | Output KiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| docxleaf | 0.0.1 | 88.1 | 1.0 x (baseline) | 66.4 | 24 | 36.7 | 588.8 |
| mammoth.js | 1.13.1 | 485.3 | 5.5 x slower | 462.4 | 5 | 248.3 | 577.2 |
| markitdown | 0.1.10 | 4033.0 | 45.8 x slower | 3287.5 | 5 | 187.3 | 583.4 |

## tables.docx (253 KiB)

| Tool | Version | Median ms | Speed vs docxleaf | Min ms | Runs | Peak RSS MiB | Output KiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| docxleaf | 0.0.1 | 236.7 | 1.0 x (baseline) | 226.9 | 8 | 137.8 | 786.2 |
| mammoth.js | 1.13.1 | 2091.6 | 8.8 x slower | 1951.2 | 5 | 738.8 | 717.8 |
| markitdown | 0.1.10 | 16843.6 | 71.2 x slower | 15701.6 | 5 | 405.9 | 791.3 |

## Runtime start without converting

Peak RSS of a process that starts the runtime and loads the library, then exits. The empty process shows the floor that every row inherits from this script's own memory at fork.

| Tool | Peak RSS MiB |
| --- | ---: |
| empty process (sh -c :) | 15.7 |
| docxleaf | 15.7 |
| mammoth.js | 48.2 |
| markitdown | 83.2 |
