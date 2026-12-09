//! Recoverable problems found while walking a HEIC file (DEC-025).
//!
//! A fifth issue type, kept apart from the JPEG, PNG and WebP ones and the TIFF `ParseIssue`
//! so a caller can tell which layer found the problem.

use core::fmt;

use crate::error::Error;

/// One recoverable problem found while walking a HEIC (ISOBMFF) file.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct HeicIssue {
    error: Error,
    offset: usize,
}

impl HeicIssue {
    pub(crate) fn new(error: Error, offset: usize) -> HeicIssue {
        HeicIssue { error, offset }
    }

    /// What went wrong: the existing typed error.
    pub fn error(&self) -> &Error {
        &self.error
    }

    /// Input offset where the problem was found: the box's own offset for a
    /// box-level issue, the end of the input for a missing box.
    pub fn offset(&self) -> usize {
        self.offset
    }
}

impl fmt::Display for HeicIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (at offset {})", self.error, self.offset)
    }
}
