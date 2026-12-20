/// Checks if a string is not empty and contains only numeric characters.
///
/// Uses [`char::is_numeric`], so Unicode digits from any script are accepted.
///
/// # Examples
///
/// ```
/// use rust_string_utils::is_numeric;
/// assert!(is_numeric("123"));
/// assert!(!is_numeric("12 3"));
/// assert!(!is_numeric("-123"));
/// assert!(!is_numeric(""));
/// ```
pub fn is_numeric(text: &str) -> bool {
    !text.is_empty() && text.chars().all(char::is_numeric)
}

/// Checks if a string contains only numeric characters or spaces. An empty string is accepted.
///
/// # Examples
///
/// ```
/// use rust_string_utils::is_numeric_space;
/// assert!(is_numeric_space("12 3"));
/// assert!(is_numeric_space(""));
/// assert!(!is_numeric_space("12-3"));
/// ```
pub fn is_numeric_space(text: &str) -> bool {
    text.chars().all(|c| c.is_numeric() || c == ' ')
}

/// Checks if a string contains only whitespace. An empty string is accepted.
///
/// # Examples
///
/// ```
/// use rust_string_utils::is_whitespace;
/// assert!(is_whitespace(" \t\n"));
/// assert!(is_whitespace(""));
/// assert!(!is_whitespace("ab c"));
/// ```
pub fn is_whitespace(text: &str) -> bool {
    text.chars().all(char::is_whitespace)
}

/// Checks if a string is not empty.
///
/// # Examples
///
/// ```
/// use rust_string_utils::is_not_empty;
/// assert!(is_not_empty(" "));
/// assert!(!is_not_empty(""));
/// ```
pub fn is_not_empty(text: &str) -> bool {
    !text.is_empty()
}

/// Checks if a string contains at least one non-whitespace character.
///
/// # Examples
///
/// ```
/// use rust_string_utils::is_not_blank;
/// assert!(is_not_blank(" bob "));
/// assert!(!is_not_blank("  "));
/// ```
pub fn is_not_blank(text: &str) -> bool {
    !text.trim().is_empty()
}

/// Checks if any of the strings is empty.
///
/// # Examples
///
/// ```
/// use rust_string_utils::is_any_empty;
/// assert!(is_any_empty(&["foo", ""]));
/// assert!(!is_any_empty(&["foo", " "]));
/// ```
pub fn is_any_empty(values: &[&str]) -> bool {
    values.iter().any(|value| value.is_empty())
}

/// Checks if none of the strings is empty.
///
/// # Examples
///
/// ```
/// use rust_string_utils::is_none_empty;
/// assert!(is_none_empty(&["foo", "bar"]));
/// assert!(!is_none_empty(&["foo", ""]));
/// ```
pub fn is_none_empty(values: &[&str]) -> bool {
    !is_any_empty(values)
}

/// Checks if all of the strings are empty.
///
/// # Examples
///
/// ```
/// use rust_string_utils::is_all_empty;
/// assert!(is_all_empty(&["", ""]));
/// assert!(!is_all_empty(&["", " "]));
/// ```
pub fn is_all_empty(values: &[&str]) -> bool {
    values.iter().all(|value| value.is_empty())
}

/// Checks if any of the strings is empty or contains only whitespace.
///
/// # Examples
///
/// ```
/// use rust_string_utils::is_any_blank;
/// assert!(is_any_blank(&["foo", "  "]));
/// assert!(!is_any_blank(&["foo", "bar"]));
/// ```
pub fn is_any_blank(values: &[&str]) -> bool {
    values.iter().any(|value| value.trim().is_empty())
}

/// Checks if none of the strings is empty or contains only whitespace.
///
/// # Examples
///
/// ```
/// use rust_string_utils::is_none_blank;
/// assert!(is_none_blank(&["foo", "bar"]));
/// assert!(!is_none_blank(&["foo", "  "]));
/// ```
pub fn is_none_blank(values: &[&str]) -> bool {
    !is_any_blank(values)
}

/// Checks if all of the strings are empty or contain only whitespace.
///
/// # Examples
///
/// ```
/// use rust_string_utils::is_all_blank;
/// assert!(is_all_blank(&["", "  "]));
/// assert!(!is_all_blank(&["foo", "  "]));
/// ```
pub fn is_all_blank(values: &[&str]) -> bool {
    values.iter().all(|value| value.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_numeric() {
        assert!(!is_numeric(""));
        assert!(!is_numeric("  "));
        assert!(is_numeric("123"));
        assert!(is_numeric("\u{0967}\u{0968}\u{0969}"));
        assert!(!is_numeric("12 3"));
        assert!(!is_numeric("ab2c"));
        assert!(!is_numeric("12-3"));
        assert!(!is_numeric("12.3"));
        assert!(!is_numeric("-123"));
        assert!(!is_numeric("+123"));
    }

    #[test]
    fn test_is_numeric_space() {
        assert!(is_numeric_space(""));
        assert!(is_numeric_space("  "));
        assert!(is_numeric_space("123"));
        assert!(is_numeric_space("12 3"));
        assert!(!is_numeric_space("ab2c"));
        assert!(!is_numeric_space("12-3"));
        assert!(!is_numeric_space("12\t3"));
    }

    #[test]
    fn test_is_whitespace() {
        assert!(is_whitespace(""));
        assert!(is_whitespace("  "));
        assert!(is_whitespace(" \t\r\n"));
        assert!(!is_whitespace("abc"));
        assert!(!is_whitespace("ab c"));
    }

    #[test]
    fn test_is_not_empty_and_blank() {
        assert!(!is_not_empty(""));
        assert!(is_not_empty(" "));
        assert!(is_not_empty("bob"));
        assert!(!is_not_blank(""));
        assert!(!is_not_blank(" "));
        assert!(is_not_blank("bob"));
        assert!(is_not_blank("  bob  "));
    }

    #[test]
    fn test_empty_groups() {
        assert!(!is_any_empty(&[]));
        assert!(is_any_empty(&["", "bar"]));
        assert!(!is_any_empty(&[" ", "bar"]));
        assert!(is_none_empty(&[]));
        assert!(is_none_empty(&["foo", "bar"]));
        assert!(!is_none_empty(&["foo", ""]));
        assert!(is_all_empty(&[]));
        assert!(is_all_empty(&["", ""]));
        assert!(!is_all_empty(&["", "bar"]));
    }

    #[test]
    fn test_blank_groups() {
        assert!(!is_any_blank(&[]));
        assert!(is_any_blank(&["  ", "bar"]));
        assert!(!is_any_blank(&["foo", "bar"]));
        assert!(is_none_blank(&[]));
        assert!(is_none_blank(&["foo", "bar"]));
        assert!(!is_none_blank(&["foo", " "]));
        assert!(is_all_blank(&[]));
        assert!(is_all_blank(&["", " "]));
        assert!(!is_all_blank(&[" ", "bar"]));
    }
}
