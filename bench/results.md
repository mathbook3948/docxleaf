# Benchmark results

- Date: 2026-12-08
- CPU: Intel(R) Xeon(R) Processor @ 2.30GHz
- Cores: 4
- OS: Linux 6.18.44-fc-v1362 (x86_64)
- rustc: rustc 1.100.0 (0ef1bc386 2026-11-09)
- node: v22.23.5
- python: 3.13.18

## small.docx (36 KiB)

| Tool | Version | Median ms | Speed vs docxleaf | Min ms | Runs | Peak RSS MiB | Output KiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| docxleaf | 0.0.1 | 4.0 | 1.0 x (baseline) | 3.9 | 439 | 3.6 | 1.4 |
| mammoth.js | 1.13.1 | 33.0 | 8.2 x slower | 28.5 | 38 | 76.6 | 1.3 |
| markitdown | 0.1.10 | 99.6 | 24.7 x slower | 89.8 | 17 | 107.4 | 1.4 |

## report.docx (189 KiB)

| Tool | Version | Median ms | Speed vs docxleaf | Min ms | Runs | Peak RSS MiB | Output KiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| docxleaf | 0.0.1 | 37.5 | 1.0 x (baseline) | 36.0 | 49 | 11.3 | 588.8 |
| mammoth.js | 1.13.1 | 455.6 | 12.1 x slower | 418.0 | 5 | 242.8 | 577.2 |
| markitdown | 0.1.10 | 2956.9 | 78.8 x slower | 2804.6 | 5 | 172.7 | 583.4 |

## tables.docx (253 KiB)

| Tool | Version | Median ms | Speed vs docxleaf | Min ms | Runs | Peak RSS MiB | Output KiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| docxleaf | 0.0.1 | 121.1 | 1.0 x (baseline) | 116.8 | 17 | 38.5 | 786.2 |
| mammoth.js | 1.13.1 | 1572.3 | 13.0 x slower | 1497.5 | 5 | 734.9 | 717.8 |
| markitdown | 0.1.10 | 13546.5 | 111.8 x slower | 13155.0 | 5 | 391.2 | 791.3 |

## Runtime start without converting

Peak RSS of a process that starts the runtime and loads the library, then exits.

| Tool | Peak RSS MiB |
| --- | ---: |
| docxleaf | 2.2 |
| mammoth.js | 47.4 |
| markitdown | 67.9 |
