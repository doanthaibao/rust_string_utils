use crate::utils::text::{prefix_len_ignore_case, suffix_start_ignore_case};

/// Checks if a string starts with `prefix`, ignoring case.
///
/// # Examples
///
/// ```
/// use rust_string_utils::starts_with_ignore_case;
/// assert!(starts_with_ignore_case("abcdef", "ABC"));
/// assert!(!starts_with_ignore_case("abcdef", "DEF"));
/// ```
pub fn starts_with_ignore_case(text: &str, prefix: &str) -> bool {
    prefix_len_ignore_case(text, prefix).is_some()
}

/// Checks if a string ends with `suffix`, ignoring case.
///
/// # Examples
///
/// ```
/// use rust_string_utils::ends_with_ignore_case;
/// assert!(ends_with_ignore_case("abcdef", "DEF"));
/// assert!(!ends_with_ignore_case("abcdef", "ABC"));
/// ```
pub fn ends_with_ignore_case(text: &str, suffix: &str) -> bool {
    suffix_start_ignore_case(text, suffix).is_some()
}

/// Checks if a string starts with any of the prefixes.
///
/// # Examples
///
/// ```
/// use rust_string_utils::starts_with_any;
/// assert!(starts_with_any("abcxyz", &["xyz", "abc"]));
/// assert!(!starts_with_any("abcxyz", &["xyz", "ABC"]));
/// ```
pub fn starts_with_any(text: &str, prefixes: &[&str]) -> bool {
    prefixes.iter().any(|prefix| text.starts_with(prefix))
}

/// Checks if a string ends with any of the suffixes.
///
/// # Examples
///
/// ```
/// use rust_string_utils::ends_with_any;
/// assert!(ends_with_any("abcxyz", &["abc", "xyz"]));
/// assert!(!ends_with_any("abcxyz", &["abc", "XYZ"]));
/// ```
pub fn ends_with_any(text: &str, suffixes: &[&str]) -> bool {
    suffixes.iter().any(|suffix| text.ends_with(suffix))
}

/// Checks if a string equals any of the candidates.
///
/// # Examples
///
/// ```
/// use rust_string_utils::equals_any;
/// assert!(equals_any("abc", &["xyz", "abc"]));
/// assert!(!equals_any("abc", &["xyz", "ABC"]));
/// ```
pub fn equals_any(text: &str, candidates: &[&str]) -> bool {
    candidates.contains(&text)
}

/// Checks if a string equals any of the candidates, ignoring case.
///
/// # Examples
///
/// ```
/// use rust_string_utils::equals_any_ignore_case;
/// assert!(equals_any_ignore_case("abc", &["xyz", "ABC"]));
/// assert!(!equals_any_ignore_case("abc", &["xyz", "abcd"]));
/// ```
pub fn equals_any_ignore_case(text: &str, candidates: &[&str]) -> bool {
    candidates
        .iter()
        .any(|candidate| prefix_len_ignore_case(text, candidate) == Some(text.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_starts_with_ignore_case() {
        assert!(starts_with_ignore_case("", ""));
        assert!(starts_with_ignore_case("abcdef", ""));
        assert!(starts_with_ignore_case("abcdef", "abc"));
        assert!(starts_with_ignore_case("ABCDEF", "abc"));
        assert!(starts_with_ignore_case("abcdef", "ABC"));
        assert!(!starts_with_ignore_case("abcdef", "def"));
        assert!(!starts_with_ignore_case("ab", "abc"));
    }

    #[test]
    fn test_ends_with_ignore_case() {
        assert!(ends_with_ignore_case("", ""));
        assert!(ends_with_ignore_case("abcdef", ""));
        assert!(ends_with_ignore_case("abcdef", "def"));
        assert!(ends_with_ignore_case("ABCDEF", "def"));
        assert!(!ends_with_ignore_case("ABCDEF", "cde"));
        assert!(!ends_with_ignore_case("ef", "def"));
    }

    #[test]
    fn test_starts_with_any() {
        assert!(!starts_with_any("", &[]));
        assert!(!starts_with_any("abcxyz", &[]));
        assert!(starts_with_any("abcxyz", &[""]));
        assert!(starts_with_any("abcxyz", &["abc"]));
        assert!(starts_with_any("abcxyz", &["xyz", "abc"]));
        assert!(!starts_with_any("abcxyz", &["xyz", "ABCX"]));
    }

    #[test]
    fn test_ends_with_any() {
        assert!(!ends_with_any("", &[]));
        assert!(!ends_with_any("abcxyz", &[]));
        assert!(ends_with_any("abcxyz", &[""]));
        assert!(ends_with_any("abcxyz", &["xyz"]));
        assert!(ends_with_any("abcxyz", &["abc", "xyz"]));
        assert!(!ends_with_any("abcXYZ", &["def", "xyz"]));
    }

    #[test]
    fn test_equals_any() {
        assert!(!equals_any("", &[]));
        assert!(!equals_any("abc", &[]));
        assert!(equals_any("", &[""]));
        assert!(equals_any("abc", &["abc", "def"]));
        assert!(!equals_any("abc", &["ABC", "DEF"]));
    }

    #[test]
    fn test_equals_any_ignore_case() {
        assert!(!equals_any_ignore_case("", &[]));
        assert!(!equals_any_ignore_case("abc", &[]));
        assert!(equals_any_ignore_case("", &[""]));
        assert!(equals_any_ignore_case("abc", &["abc", "def"]));
        assert!(equals_any_ignore_case("abc", &["ABC", "DEF"]));
        assert!(!equals_any_ignore_case("abc", &["AB", "ABCD"]));
    }
}
