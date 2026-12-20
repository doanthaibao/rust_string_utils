use std::fmt;

/// Errors returned by the string utilities that can reject their arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StringUtilsError {
    /// The requested width is too small to hold the abbreviation marker and at least one character.
    AbbreviationWidthTooSmall {
        /// The smallest width that would have been accepted.
        min_width: usize,
    },
    /// Repeated replacement did not settle because the output of one replacement is the input of another.
    ReplacementCycle,
}

impl fmt::Display for StringUtilsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AbbreviationWidthTooSmall { min_width } => {
                write!(f, "minimum abbreviation width is {}", min_width)
            }
            Self::ReplacementCycle => {
                write!(f, "output of one replacement is the input of another")
            }
        }
    }
}

impl std::error::Error for StringUtilsError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_display() {
        assert_eq!(
            StringUtilsError::AbbreviationWidthTooSmall { min_width: 4 }.to_string(),
            "minimum abbreviation width is 4"
        );
        assert_eq!(
            StringUtilsError::ReplacementCycle.to_string(),
            "output of one replacement is the input of another"
        );
    }
}
