use std::fs;
use std::hint::black_box;
use std::process::ExitCode;
use std::time::Instant;

fn convert(bytes: &[u8]) -> Result<usize, docxleaf::Error> {
    docxleaf::to_markdown(black_box(bytes)).map(|markdown| black_box(markdown).len())
}

fn median(sorted: &[f64]) -> f64 {
    let middle = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        sorted[middle]
    } else {
        (sorted[middle - 1] + sorted[middle]) / 2.0
    }
}

fn time(bytes: &[u8], runs: usize) -> Result<String, docxleaf::Error> {
    let mut output_bytes = 0;
    let mut millis = Vec::with_capacity(runs);
    convert(bytes)?;
    for _ in 0..runs {
        let start = Instant::now();
        output_bytes = convert(bytes)?;
        millis.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    millis.sort_by(f64::total_cmp);
    Ok(format!(
        "{{\"median_ms\":{:.3},\"min_ms\":{:.3},\"output_bytes\":{output_bytes}}}",
        median(&millis),
        millis[0]
    ))
}

fn peak() -> Option<String> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    let kib = status
        .lines()
        .find_map(|line| line.strip_prefix("VmHWM:"))?
        .trim()
        .trim_end_matches("kB")
        .trim()
        .parse::<u64>()
        .ok()?;
    Some(format!("{{\"peak_rss_kib\":{kib}}}"))
}

fn run(arguments: &[String]) -> Result<Option<String>, String> {
    let read = |path: &String| fs::read(path).map_err(|error| format!("{path}: {error}"));
    let failed = |error: docxleaf::Error| error.to_string();
    match arguments {
        [mode] if mode == "noop" => Ok(peak()),
        [mode, path] if mode == "convert" => {
            let markdown = docxleaf::to_markdown(&read(path)?).map_err(failed)?;
            Ok(Some(markdown))
        }
        [mode, flag, path] if mode == "convert" && flag == "--embed-images" => {
            let options = docxleaf::Options::default().embed_images(true);
            let markdown = docxleaf::to_markdown_with(&read(path)?, &options).map_err(failed)?;
            Ok(Some(markdown))
        }
        [mode, path] if mode == "once" => {
            convert(&read(path)?).map_err(failed)?;
            Ok(peak())
        }
        [mode, path, runs] if mode == "time" => {
            let runs = runs
                .parse::<usize>()
                .ok()
                .filter(|runs| *runs > 0)
                .ok_or("runs must be a positive integer")?;
            time(&read(path)?, runs).map(Some).map_err(failed)
        }
        _ => Err("usage: docxleaf-bench time <file.docx> <runs> | once <file.docx> | convert [--embed-images] <file.docx> | noop".into()),
    }
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match run(&arguments) {
        Ok(line) => {
            if let Some(line) = line {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}
