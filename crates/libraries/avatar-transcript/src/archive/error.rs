use std::fmt;
use std::io;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArchiveError {
    message: String,
}

pub type ArchiveResult<Value> = Result<Value, ArchiveError>;

impl ArchiveError {
    #[must_use]
    pub fn new(cause: impl fmt::Display) -> Self {
        Self {
            message: cause.to_string(),
        }
    }
}

impl fmt::Display for ArchiveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for ArchiveError {}

impl From<ArchiveError> for io::Error {
    fn from(error: ArchiveError) -> Self {
        Self::other(error)
    }
}
