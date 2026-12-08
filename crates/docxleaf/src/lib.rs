//! Reads DOCX files into structured, Markdown-like text.
//!
//! [`to_markdown`] reads a DOCX file and renders its headings, paragraphs, lists, tables, links,
//! images, and notes as CommonMark with GitHub tables and footnotes. [`to_markdown_with`] does the
//! same within the [`Limits`] it is given.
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

mod anchors;
mod body;
mod error;
#[cfg(test)]
mod fixture;
mod limits;
mod markdown;
mod math;
mod model;
mod numbering;
mod package;
mod styles;
mod symbols;
mod xml;
mod zip;

pub use error::Error;
pub use error::ErrorKind;
pub use limits::Limits;

/// Reads a DOCX file with the default [`Limits`] and renders it as Markdown.
pub fn to_markdown(bytes: &[u8]) -> Result<String, Error> {
    to_markdown_with(bytes, &Limits::default())
}

/// Reads a DOCX file and renders it as Markdown, failing with [`ErrorKind::LimitExceeded`] once it
/// passes `limits`.
pub fn to_markdown_with(bytes: &[u8], limits: &Limits) -> Result<String, Error> {
    let mut package = package::Package::open(bytes, limits)?;
    Ok(body::read(&mut package)?.to_markdown())
}

#[cfg(test)]
#[path = "lib.test.rs"]
mod tests;
