/// Capitalizes a string by changing its first character to upper case.
///
/// # Examples
///
/// ```
/// use rust_string_utils::capitalize;
/// assert_eq!(capitalize("cat"), "Cat");
/// assert_eq!(capitalize("cAt"), "CAt");
/// ```
pub fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// Uncapitalizes a string by changing its first character to lower case.
///
/// # Examples
///
/// ```
/// use rust_string_utils::uncapitalize;
/// assert_eq!(uncapitalize("Cat"), "cat");
/// assert_eq!(uncapitalize("CAT"), "cAT");
/// ```
pub fn uncapitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// Checks if a string is not empty and contains only lower case characters.
///
/// # Examples
///
/// ```
/// use rust_string_utils::is_all_lower_case;
/// assert!(is_all_lower_case("abc"));
/// assert!(!is_all_lower_case("abC"));
/// assert!(!is_all_lower_case(""));
/// ```
pub fn is_all_lower_case(text: &str) -> bool {
    !text.is_empty() && text.chars().all(char::is_lowercase)
}

/// Checks if a string is not empty and contains only upper case characters.
///
/// # Examples
///
/// ```
/// use rust_string_utils::is_all_upper_case;
/// assert!(is_all_upper_case("ABC"));
/// assert!(!is_all_upper_case("aBC"));
/// assert!(!is_all_upper_case(""));
/// ```
pub fn is_all_upper_case(text: &str) -> bool {
    !text.is_empty() && text.chars().all(char::is_uppercase)
}

/// Checks if a string contains both upper case and lower case characters.
///
/// # Examples
///
/// ```
/// use rust_string_utils::is_mixed_case;
/// assert!(is_mixed_case("aBc"));
/// assert!(!is_mixed_case("abc"));
/// assert!(!is_mixed_case("A"));
/// ```
pub fn is_mixed_case(text: &str) -> bool {
    text.chars().any(char::is_uppercase) && text.chars().any(char::is_lowercase)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_capitalize() {
        assert_eq!(capitalize(""), "");
        assert_eq!(capitalize("cat"), "Cat");
        assert_eq!(capitalize("cAt"), "CAt");
        assert_eq!(capitalize("'cat'"), "'cat'");
        assert_eq!(capitalize("élan"), "Élan");
    }

    #[test]
    fn test_uncapitalize() {
        assert_eq!(uncapitalize(""), "");
        assert_eq!(uncapitalize("cat"), "cat");
        assert_eq!(uncapitalize("Cat"), "cat");
        assert_eq!(uncapitalize("CAT"), "cAT");
    }

    #[test]
    fn test_is_all_lower_case() {
        assert!(!is_all_lower_case(""));
        assert!(!is_all_lower_case("  "));
        assert!(is_all_lower_case("abc"));
        assert!(!is_all_lower_case("abC"));
        assert!(!is_all_lower_case("ab c"));
        assert!(!is_all_lower_case("ab1c"));
    }

    #[test]
    fn test_is_all_upper_case() {
        assert!(!is_all_upper_case(""));
        assert!(!is_all_upper_case("  "));
        assert!(is_all_upper_case("ABC"));
        assert!(!is_all_upper_case("aBC"));
        assert!(!is_all_upper_case("A C"));
        assert!(!is_all_upper_case("A1C"));
    }

    #[test]
    fn test_is_mixed_case() {
        assert!(!is_mixed_case(""));
        assert!(!is_mixed_case(" "));
        assert!(!is_mixed_case("A"));
        assert!(!is_mixed_case("ABC"));
        assert!(!is_mixed_case("abc"));
        assert!(is_mixed_case("aBc"));
        assert!(is_mixed_case("A c"));
        assert!(is_mixed_case("A1c"));
    }
}
