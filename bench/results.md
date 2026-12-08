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
| docxleaf | 0.0.1 | 5.6 | 1.0 x (baseline) | 5.3 | 297 | 6.9 | 1.4 |
| mammoth.js | 1.13.1 | 35.2 | 6.3 x slower | 31.3 | 35 | 76.7 | 1.3 |
| markitdown | 0.1.10 | 131.4 | 23.5 x slower | 101.3 | 14 | 107.3 | 1.4 |

## report.docx (189 KiB)

| Tool | Version | Median ms | Speed vs docxleaf | Min ms | Runs | Peak RSS MiB | Output KiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| docxleaf | 0.0.1 | 68.0 | 1.0 x (baseline) | 63.0 | 32 | 36.6 | 588.8 |
| mammoth.js | 1.13.1 | 615.4 | 9.0 x slower | 537.2 | 5 | 242.2 | 577.2 |
| markitdown | 0.1.10 | 3220.8 | 47.4 x slower | 2923.3 | 5 | 172.6 | 583.4 |

## tables.docx (253 KiB)

| Tool | Version | Median ms | Speed vs docxleaf | Min ms | Runs | Peak RSS MiB | Output KiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| docxleaf | 0.0.1 | 240.3 | 1.0 x (baseline) | 234.1 | 8 | 137.7 | 786.2 |
| mammoth.js | 1.13.1 | 2190.7 | 9.1 x slower | 1986.7 | 5 | 737.6 | 717.8 |
| markitdown | 0.1.10 | 15017.5 | 62.5 x slower | 13960.8 | 5 | 391.2 | 791.3 |

## Runtime start without converting

Peak RSS of a process that starts the runtime and loads the library, then exits.

| Tool | Peak RSS MiB |
| --- | ---: |
| docxleaf | 2.2 |
| mammoth.js | 47.4 |
| markitdown | 68.0 |
