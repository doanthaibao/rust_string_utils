/// Returns the string, or `default` when it is `None`.
///
/// # Examples
///
/// ```
/// use rust_string_utils::default_string;
/// assert_eq!(default_string(None, "NULL"), "NULL");
/// assert_eq!(default_string(Some("bat"), "NULL"), "bat");
/// assert_eq!(default_string(Some(""), "NULL"), "");
/// ```
pub fn default_string(text: Option<&str>, default: &str) -> String {
    text.unwrap_or(default).to_string()
}

/// Returns the string, or `default` when it is empty.
///
/// # Examples
///
/// ```
/// use rust_string_utils::default_if_empty;
/// assert_eq!(default_if_empty("", "NULL"), "NULL");
/// assert_eq!(default_if_empty(" ", "NULL"), " ");
/// ```
pub fn default_if_empty(text: &str, default: &str) -> String {
    if text.is_empty() { default } else { text }.to_string()
}

/// Returns the string, or `default` when it is empty or contains only whitespace.
///
/// # Examples
///
/// ```
/// use rust_string_utils::default_if_blank;
/// assert_eq!(default_if_blank(" ", "NULL"), "NULL");
/// assert_eq!(default_if_blank("bat", "NULL"), "bat");
/// ```
pub fn default_if_blank(text: &str, default: &str) -> String {
    if text.trim().is_empty() {
        default
    } else {
        text
    }
    .to_string()
}

/// Returns the string, or the value produced by `supplier` when it is empty.
///
/// # Examples
///
/// ```
/// use rust_string_utils::get_if_empty;
/// assert_eq!(get_if_empty("", || "NULL".to_string()), "NULL");
/// assert_eq!(get_if_empty("bat", || "NULL".to_string()), "bat");
/// ```
pub fn get_if_empty<F>(text: &str, supplier: F) -> String
where
    F: FnOnce() -> String,
{
    if text.is_empty() {
        supplier()
    } else {
        text.to_string()
    }
}

/// Returns the string, or the value produced by `supplier` when it is empty or contains only whitespace.
///
/// # Examples
///
/// ```
/// use rust_string_utils::get_if_blank;
/// assert_eq!(get_if_blank(" ", || "NULL".to_string()), "NULL");
/// assert_eq!(get_if_blank("bat", || "NULL".to_string()), "bat");
/// ```
pub fn get_if_blank<F>(text: &str, supplier: F) -> String
where
    F: FnOnce() -> String,
{
    if text.trim().is_empty() {
        supplier()
    } else {
        text.to_string()
    }
}

/// Returns the first string that is not empty.
///
/// # Examples
///
/// ```
/// use rust_string_utils::first_non_empty;
/// assert_eq!(first_non_empty(&["", " ", "abc"]), Some(" "));
/// assert_eq!(first_non_empty(&["", ""]), None);
/// ```
pub fn first_non_empty<'a>(values: &[&'a str]) -> Option<&'a str> {
    values.iter().copied().find(|value| !value.is_empty())
}

/// Returns the first string that contains at least one non-whitespace character.
///
/// # Examples
///
/// ```
/// use rust_string_utils::first_non_blank;
/// assert_eq!(first_non_blank(&["", " ", "abc"]), Some("abc"));
/// assert_eq!(first_non_blank(&["", " "]), None);
/// ```
pub fn first_non_blank<'a>(values: &[&'a str]) -> Option<&'a str> {
    values
        .iter()
        .copied()
        .find(|value| !value.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_string() {
        assert_eq!(default_string(None, "NULL"), "NULL");
        assert_eq!(default_string(Some(""), "NULL"), "");
        assert_eq!(default_string(Some("bat"), "NULL"), "bat");
    }

    #[test]
    fn test_default_if_empty() {
        assert_eq!(default_if_empty("", "NULL"), "NULL");
        assert_eq!(default_if_empty(" ", "NULL"), " ");
        assert_eq!(default_if_empty("bat", "NULL"), "bat");
        assert_eq!(default_if_empty("", ""), "");
    }

    #[test]
    fn test_default_if_blank() {
        assert_eq!(default_if_blank("", "NULL"), "NULL");
        assert_eq!(default_if_blank(" ", "NULL"), "NULL");
        assert_eq!(default_if_blank("bat", "NULL"), "bat");
    }

    #[test]
    fn test_get_if_empty() {
        assert_eq!(get_if_empty("", || "NULL".to_string()), "NULL");
        assert_eq!(get_if_empty(" ", || "NULL".to_string()), " ");
        assert_eq!(get_if_empty("bat", || "NULL".to_string()), "bat");
    }

    #[test]
    fn test_get_if_blank() {
        assert_eq!(get_if_blank("", || "NULL".to_string()), "NULL");
        assert_eq!(get_if_blank(" ", || "NULL".to_string()), "NULL");
        assert_eq!(get_if_blank("bat", || "NULL".to_string()), "bat");
    }

    #[test]
    fn test_first_non_empty() {
        assert_eq!(first_non_empty(&[]), None);
        assert_eq!(first_non_empty(&["", ""]), None);
        assert_eq!(first_non_empty(&["", " "]), Some(" "));
        assert_eq!(first_non_empty(&["abc", "xyz"]), Some("abc"));
        assert_eq!(first_non_empty(&["", "xyz"]), Some("xyz"));
    }

    #[test]
    fn test_first_non_blank() {
        assert_eq!(first_non_blank(&[]), None);
        assert_eq!(first_non_blank(&["", " "]), None);
        assert_eq!(first_non_blank(&["abc", "xyz"]), Some("abc"));
        assert_eq!(first_non_blank(&["", " ", "xyz"]), Some("xyz"));
    }
}
