/// Wraps a string with `wrap_with` on both sides.
///
/// The string is returned unchanged when it or `wrap_with` is empty.
///
/// # Examples
///
/// ```
/// use rust_string_utils::wrap;
/// assert_eq!(wrap("ab", "'"), "'ab'");
/// assert_eq!(wrap("'ab'", "'"), "''ab''");
/// ```
pub fn wrap(text: &str, wrap_with: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    format!("{}{}{}", wrap_with, text, wrap_with)
}

/// Wraps a string with `wrap_with`, adding it only to the sides where it is missing.
///
/// The string is returned unchanged when it or `wrap_with` is empty.
///
/// # Examples
///
/// ```
/// use rust_string_utils::wrap_if_missing;
/// assert_eq!(wrap_if_missing("ab", "/"), "/ab/");
/// assert_eq!(wrap_if_missing("/ab", "/"), "/ab/");
/// ```
pub fn wrap_if_missing(text: &str, wrap_with: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let prefix = if text.starts_with(wrap_with) {
        ""
    } else {
        wrap_with
    };
    let suffix = if text.ends_with(wrap_with) {
        ""
    } else {
        wrap_with
    };
    format!("{}{}{}", prefix, text, suffix)
}

/// Removes `wrap_token` from both sides of a string, when it is present on both sides.
///
/// # Examples
///
/// ```
/// use rust_string_utils::unwrap;
/// assert_eq!(unwrap("'abc'", "'"), "abc");
/// assert_eq!(unwrap("'abc", "'"), "'abc");
/// ```
pub fn unwrap(text: &str, wrap_token: &str) -> String {
    text.strip_prefix(wrap_token)
        .and_then(|rest| rest.strip_suffix(wrap_token))
        .unwrap_or(text)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wrap() {
        assert_eq!(wrap("", "'"), "");
        assert_eq!(wrap("ab", ""), "ab");
        assert_eq!(wrap("ab", "x"), "xabx");
        assert_eq!(wrap("ab", "\""), "\"ab\"");
        assert_eq!(wrap("\"ab\"", "\""), "\"\"ab\"\"");
        assert_eq!(wrap("ab", "'"), "'ab'");
        assert_eq!(wrap("'abcd'", "'"), "''abcd''");
    }

    #[test]
    fn test_wrap_if_missing() {
        assert_eq!(wrap_if_missing("", "'"), "");
        assert_eq!(wrap_if_missing("ab", ""), "ab");
        assert_eq!(wrap_if_missing("ab", "x"), "xabx");
        assert_eq!(wrap_if_missing("ab", "\""), "\"ab\"");
        assert_eq!(wrap_if_missing("\"ab\"", "\""), "\"ab\"");
        assert_eq!(wrap_if_missing("/", "/"), "/");
        assert_eq!(wrap_if_missing("a/b/c", "/"), "/a/b/c/");
        assert_eq!(wrap_if_missing("/a/b/c", "/"), "/a/b/c/");
        assert_eq!(wrap_if_missing("a/b/c/", "/"), "/a/b/c/");
    }

    #[test]
    fn test_unwrap() {
        assert_eq!(unwrap("", "'"), "");
        assert_eq!(unwrap("a", "a"), "a");
        assert_eq!(unwrap("aa", "a"), "");
        assert_eq!(unwrap("'abc'", "'"), "abc");
        assert_eq!(unwrap("\"abc\"", "\""), "abc");
        assert_eq!(unwrap("AABabcBAA", "AA"), "BabcB");
        assert_eq!(unwrap("A", "#"), "A");
        assert_eq!(unwrap("#A", "#"), "#A");
        assert_eq!(unwrap("A#", "#"), "A#");
        assert_eq!(unwrap("abc", ""), "abc");
    }
}
