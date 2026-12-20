use crate::utils::text::find_ignore_case;

/// Checks if a string contains a search string.
///
/// # Examples
///
/// ```
/// use rust_string_utils::contains;
/// assert!(contains("abc", "bc"));
/// assert!(!contains("abc", "z"));
/// ```
pub fn contains(text: &str, search: &str) -> bool {
    text.contains(search)
}

/// Checks if a string contains a search string, ignoring case.
///
/// # Examples
///
/// ```
/// use rust_string_utils::contains_ignore_case;
/// assert!(contains_ignore_case("abc", "BC"));
/// assert!(!contains_ignore_case("abc", "Z"));
/// ```
pub fn contains_ignore_case(text: &str, search: &str) -> bool {
    find_ignore_case(text, search, 0).is_some()
}

/// Checks if a string contains any of the search strings.
///
/// # Examples
///
/// ```
/// use rust_string_utils::contains_any;
/// assert!(contains_any("abcd", &["z", "cd"]));
/// assert!(!contains_any("abcd", &["z", "y"]));
/// ```
pub fn contains_any(text: &str, searches: &[&str]) -> bool {
    searches.iter().any(|search| text.contains(search))
}

/// Checks if a string contains any of the search strings, ignoring case.
///
/// # Examples
///
/// ```
/// use rust_string_utils::contains_any_ignore_case;
/// assert!(contains_any_ignore_case("abcd", &["z", "CD"]));
/// assert!(!contains_any_ignore_case("abcd", &["z", "Y"]));
/// ```
pub fn contains_any_ignore_case(text: &str, searches: &[&str]) -> bool {
    searches
        .iter()
        .any(|search| contains_ignore_case(text, search))
}

/// Checks if a string contains any character of `search_chars`.
///
/// # Examples
///
/// ```
/// use rust_string_utils::contains_any_char;
/// assert!(contains_any_char("zzabyycdxx", "za"));
/// assert!(!contains_any_char("aba", "z"));
/// ```
pub fn contains_any_char(text: &str, search_chars: &str) -> bool {
    text.chars().any(|c| search_chars.contains(c))
}

/// Checks that a string contains none of the characters of `invalid_chars`.
///
/// # Examples
///
/// ```
/// use rust_string_utils::contains_none;
/// assert!(contains_none("abab", "xyz"));
/// assert!(!contains_none("abz", "xyz"));
/// ```
pub fn contains_none(text: &str, invalid_chars: &str) -> bool {
    !contains_any_char(text, invalid_chars)
}

/// Checks that a string contains only characters of `valid_chars`. An empty string is accepted.
///
/// # Examples
///
/// ```
/// use rust_string_utils::contains_only;
/// assert!(contains_only("abab", "abc"));
/// assert!(!contains_only("abz", "abc"));
/// ```
pub fn contains_only(text: &str, valid_chars: &str) -> bool {
    text.chars().all(|c| valid_chars.contains(c))
}

/// Checks if a string contains any whitespace character.
///
/// # Examples
///
/// ```
/// use rust_string_utils::contains_whitespace;
/// assert!(contains_whitespace("a b"));
/// assert!(!contains_whitespace("ab"));
/// ```
pub fn contains_whitespace(text: &str) -> bool {
    text.chars().any(char::is_whitespace)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_contains() {
        assert!(contains("", ""));
        assert!(contains("abc", ""));
        assert!(contains("abc", "a"));
        assert!(!contains("abc", "z"));
        assert!(!contains("abc", "A"));
    }

    #[test]
    fn test_contains_ignore_case() {
        assert!(contains_ignore_case("", ""));
        assert!(contains_ignore_case("abc", ""));
        assert!(contains_ignore_case("abc", "a"));
        assert!(!contains_ignore_case("abc", "z"));
        assert!(contains_ignore_case("abc", "A"));
        assert!(!contains_ignore_case("abc", "Z"));
        assert!(contains_ignore_case("xÉCOLEx", "école"));
    }

    #[test]
    fn test_contains_any() {
        assert!(!contains_any("", &[]));
        assert!(!contains_any("abcd", &[]));
        assert!(contains_any("abcd", &["ab", "z"]));
        assert!(contains_any("abcd", &["z", "cd"]));
        assert!(contains_any("abc", &[""]));
        assert!(!contains_any("abcd", &["AB"]));
        assert!(contains_any_ignore_case("abcd", &["z", "CD"]));
        assert!(!contains_any_ignore_case("abcd", &["z", "Y"]));
        assert!(!contains_any_ignore_case("abcd", &[]));
    }

    #[test]
    fn test_contains_any_char() {
        assert!(!contains_any_char("", "abc"));
        assert!(!contains_any_char("abc", ""));
        assert!(contains_any_char("zzabyycdxx", "za"));
        assert!(contains_any_char("zzabyycdxx", "by"));
        assert!(!contains_any_char("aba", "z"));
    }

    #[test]
    fn test_contains_none() {
        assert!(contains_none("", "abc"));
        assert!(contains_none("abc", ""));
        assert!(contains_none("abab", "xyz"));
        assert!(contains_none("ab1", "xyz"));
        assert!(!contains_none("abz", "xyz"));
    }

    #[test]
    fn test_contains_only() {
        assert!(contains_only("", "abc"));
        assert!(contains_only("", ""));
        assert!(!contains_only("ab", ""));
        assert!(contains_only("abab", "abc"));
        assert!(!contains_only("ab1", "abc"));
        assert!(!contains_only("abz", "abc"));
    }

    #[test]
    fn test_contains_whitespace() {
        assert!(!contains_whitespace(""));
        assert!(!contains_whitespace("ab"));
        assert!(contains_whitespace("a b"));
        assert!(contains_whitespace("ab\n"));
    }
}
