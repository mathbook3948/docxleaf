/// Bounds on the resources that reading one DOCX file may take.
///
/// A file that passes a bound fails with [`ErrorKind::LimitExceeded`](crate::ErrorKind::LimitExceeded)
/// rather than taking more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The most entries the ZIP archive may list.
    pub max_entries: usize,
    /// The most bytes one part may decompress to.
    pub max_part_bytes: u64,
    /// The most bytes all the parts read may decompress to together.
    pub max_total_bytes: u64,
    /// The deepest an XML element may nest.
    pub max_depth: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_entries: 10_000,
            max_part_bytes: 256 * 1024 * 1024,
            max_total_bytes: 512 * 1024 * 1024,
            max_depth: 256,
        }
    }
}
