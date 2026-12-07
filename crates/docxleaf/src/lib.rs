//! Reads DOCX files into structured, Markdown-like text.
//!
//! [`read`] parses a DOCX file into a [`Document`] of headings, paragraphs, list items, tables, and
//! notes, and [`Document::to_markdown`] renders it as CommonMark with GitHub tables and footnotes.
//! [`to_markdown`] does both.
//!
//! ```no_run
//! let bytes = std::fs::read("report.docx")?;
//! let text = docxleaf::to_markdown(&bytes)?;
//! println!("{text}");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! A DOCX file is untrusted input. Reading one never panics, and [`Limits`] bounds the memory and
//! nesting it may take.

#![warn(missing_docs)]

mod body;
mod error;
#[cfg(test)]
mod fixture;
mod limits;
mod markdown;
mod model;
mod numbering;
mod package;
mod styles;
mod xml;
mod zip;

pub use error::Error;
pub use error::ErrorKind;
pub use limits::Limits;
pub use model::Block;
pub use model::Cell;
pub use model::Document;
pub use model::Inline;
pub use model::Marker;
pub use model::Note;
pub use model::NoteKind;
pub use model::Paragraph;
pub use model::Role;
pub use model::Row;
pub use model::Table;
pub use model::TextStyle;

/// Parses a DOCX file with the default [`Limits`].
pub fn read(bytes: &[u8]) -> Result<Document, Error> {
    read_with(bytes, &Limits::default())
}

/// Parses a DOCX file, failing with [`ErrorKind::LimitExceeded`] once it passes `limits`.
pub fn read_with(bytes: &[u8], limits: &Limits) -> Result<Document, Error> {
    let mut package = package::Package::open(bytes, limits)?;
    body::read(&mut package)
}

/// Parses a DOCX file with the default [`Limits`] and renders it as Markdown.
pub fn to_markdown(bytes: &[u8]) -> Result<String, Error> {
    Ok(read(bytes)?.to_markdown())
}

#[cfg(test)]
#[path = "lib.test.rs"]
mod tests;
