/// Removes whitespace from both ends of a string.
///
/// # Examples
///
/// ```
/// use rust_string_utils::strip;
/// assert_eq!(strip("  ab c  "), "ab c");
/// ```
pub fn strip(text: &str) -> String {
    text.trim().to_string()
}

/// Removes whitespace from the start of a string.
///
/// # Examples
///
/// ```
/// use rust_string_utils::strip_start;
/// assert_eq!(strip_start("  abc  "), "abc  ");
/// ```
pub fn strip_start(text: &str) -> String {
    text.trim_start().to_string()
}

/// Removes whitespace from the end of a string.
///
/// # Examples
///
/// ```
/// use rust_string_utils::strip_end;
/// assert_eq!(strip_end("  abc  "), "  abc");
/// ```
pub fn strip_end(text: &str) -> String {
    text.trim_end().to_string()
}

/// Removes any character of `strip_chars` from both ends of a string.
///
/// # Examples
///
/// ```
/// use rust_string_utils::strip_chars;
/// assert_eq!(strip_chars("  abcyx", "xyz"), "  abc");
/// assert_eq!(strip_chars("xyabcyx", "xyz"), "abc");
/// ```
pub fn strip_chars(text: &str, strip_chars: &str) -> String {
    text.trim_matches(|c| strip_chars.contains(c)).to_string()
}

/// Removes any character of `strip_chars` from the start of a string.
///
/// # Examples
///
/// ```
/// use rust_string_utils::strip_start_chars;
/// assert_eq!(strip_start_chars("yxabc  ", "xyz"), "abc  ");
/// ```
pub fn strip_start_chars(text: &str, strip_chars: &str) -> String {
    text.trim_start_matches(|c| strip_chars.contains(c))
        .to_string()
}

/// Removes any character of `strip_chars` from the end of a string.
///
/// # Examples
///
/// ```
/// use rust_string_utils::strip_end_chars;
/// assert_eq!(strip_end_chars("  abcyx", "xyz"), "  abc");
/// assert_eq!(strip_end_chars("120.00", ".0"), "12");
/// ```
pub fn strip_end_chars(text: &str, strip_chars: &str) -> String {
    text.trim_end_matches(|c| strip_chars.contains(c))
        .to_string()
}

/// Removes whitespace from both ends of every string.
///
/// # Examples
///
/// ```
/// use rust_string_utils::strip_all;
/// assert_eq!(strip_all(&["abc", "  abc  "]), vec!["abc", "abc"]);
/// ```
pub fn strip_all(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| strip(value)).collect()
}

/// Removes whitespace from both ends of a string, returning `None` when nothing is left.
///
/// # Examples
///
/// ```
/// use rust_string_utils::strip_to_none;
/// assert_eq!(strip_to_none("  abc  "), Some("abc".to_string()));
/// assert_eq!(strip_to_none("   "), None);
/// ```
pub fn strip_to_none(text: &str) -> Option<String> {
    Some(strip(text)).filter(|stripped| !stripped.is_empty())
}

/// Removes control characters and spaces (every character up to `U+0020`) from both ends of a string.
///
/// # Examples
///
/// ```
/// use rust_string_utils::trim;
/// assert_eq!(trim("\u{1}  abc \n"), "abc");
/// ```
pub fn trim(text: &str) -> String {
    text.trim_matches(|c| c <= ' ').to_string()
}

/// Trims a string like [`trim`], returning `None` when nothing is left.
///
/// # Examples
///
/// ```
/// use rust_string_utils::trim_to_none;
/// assert_eq!(trim_to_none("  abc  "), Some("abc".to_string()));
/// assert_eq!(trim_to_none("   "), None);
/// ```
pub fn trim_to_none(text: &str) -> Option<String> {
    Some(trim(text)).filter(|trimmed| !trimmed.is_empty())
}

/// Removes whitespace from both ends of a string and collapses every inner run of whitespace
/// into a single space.
///
/// # Examples
///
/// ```
/// use rust_string_utils::normalize_space;
/// assert_eq!(normalize_space("  a \t b\n\nc "), "a b c");
/// ```
pub fn normalize_space(text: &str) -> String {
    text.split_whitespace().collect::<Vec<&str>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strip() {
        assert_eq!(strip(""), "");
        assert_eq!(strip("   "), "");
        assert_eq!(strip("abc"), "abc");
        assert_eq!(strip("  abc"), "abc");
        assert_eq!(strip("abc  "), "abc");
        assert_eq!(strip(" abc "), "abc");
        assert_eq!(strip(" ab c "), "ab c");
        assert_eq!(strip_start(" abc "), "abc ");
        assert_eq!(strip_start(""), "");
        assert_eq!(strip_end(" abc "), " abc");
        assert_eq!(strip_end(""), "");
    }

    #[test]
    fn test_strip_chars() {
        assert_eq!(strip_chars("", "xyz"), "");
        assert_eq!(strip_chars("abc", ""), "abc");
        assert_eq!(strip_chars("  abcyx", "xyz"), "  abc");
        assert_eq!(strip_chars("xyabcyx", "xyz"), "abc");
        assert_eq!(strip_start_chars("abc", ""), "abc");
        assert_eq!(strip_start_chars("yxabc  ", "xyz"), "abc  ");
        assert_eq!(strip_start_chars("yxabcxy", "xyz"), "abcxy");
        assert_eq!(strip_end_chars("abc", ""), "abc");
        assert_eq!(strip_end_chars("  abcyx", "xyz"), "  abc");
        assert_eq!(strip_end_chars("120.00", ".0"), "12");
    }

    #[test]
    fn test_strip_all() {
        assert!(strip_all(&[]).is_empty());
        assert_eq!(strip_all(&["abc", "  abc"]), vec!["abc", "abc"]);
        assert_eq!(strip_all(&["abc  ", ""]), vec!["abc", ""]);
    }

    #[test]
    fn test_strip_to_none() {
        assert_eq!(strip_to_none(""), None);
        assert_eq!(strip_to_none("   "), None);
        assert_eq!(strip_to_none("abc"), Some("abc".to_string()));
        assert_eq!(strip_to_none(" ab c "), Some("ab c".to_string()));
    }

    #[test]
    fn test_trim() {
        assert_eq!(trim(""), "");
        assert_eq!(trim("     "), "");
        assert_eq!(trim("abc"), "abc");
        assert_eq!(trim("    abc    "), "abc");
        assert_eq!(trim("\u{1}\t abc \r\n"), "abc");
        assert_eq!(trim("\u{a0}abc\u{a0}"), "\u{a0}abc\u{a0}");
        assert_eq!(trim_to_none(""), None);
        assert_eq!(trim_to_none("     "), None);
        assert_eq!(trim_to_none("    abc    "), Some("abc".to_string()));
    }

    #[test]
    fn test_normalize_space() {
        assert_eq!(normalize_space(""), "");
        assert_eq!(normalize_space("   "), "");
        assert_eq!(normalize_space("abc"), "abc");
        assert_eq!(normalize_space("  a  b \t c\n"), "a b c");
    }
}
