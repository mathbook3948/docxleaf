use std::process::ExitCode;

use docxleaf::ErrorKind;
use docxleaf::Limits;

fn main() -> ExitCode {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: upload <file.docx>");
        return ExitCode::from(2);
    };
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) => {
            eprintln!("{path}: {error}");
            return ExitCode::FAILURE;
        }
    };
    let mut limits = Limits::default();
    limits.max_part_bytes = 32 * 1024 * 1024;
    limits.max_total_bytes = 64 * 1024 * 1024;
    limits.max_tree_bytes = 128 * 1024 * 1024;
    match docxleaf::to_markdown_with(&bytes, &limits) {
        Ok(markdown) => {
            print!("{markdown}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            let reason = match error.kind() {
                ErrorKind::CompoundFile => "it is a password-protected DOCX or a legacy .doc file",
                ErrorKind::NotZip | ErrorKind::BadZip => "it is not a readable DOCX file",
                ErrorKind::MissingPart | ErrorKind::BadXml => "its contents are damaged",
                ErrorKind::LimitExceeded => "it is larger than this service accepts",
                _ => "it could not be read",
            };
            eprintln!("{path}: rejected because {reason} ({error})");
            ExitCode::FAILURE
        }
    }
}
