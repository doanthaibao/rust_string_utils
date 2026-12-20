use crate::utils::text::{prefix_len_ignore_case, suffix_start_ignore_case};

/// Removes `remove` from the beginning of a string, if it is there.
///
/// # Examples
///
/// ```
/// use rust_string_utils::remove_start;
/// assert_eq!(remove_start("www.domain.com", "www."), "domain.com");
/// assert_eq!(remove_start("domain.com", "www."), "domain.com");
/// ```
pub fn remove_start(text: &str, remove: &str) -> String {
    text.strip_prefix(remove).unwrap_or(text).to_string()
}

/// Removes `remove` from the end of a string, if it is there.
///
/// # Examples
///
/// ```
/// use rust_string_utils::remove_end;
/// assert_eq!(remove_end("www.domain.com", ".com"), "www.domain");
/// assert_eq!(remove_end("www.domain.com", "domain"), "www.domain.com");
/// ```
pub fn remove_end(text: &str, remove: &str) -> String {
    text.strip_suffix(remove).unwrap_or(text).to_string()
}

/// Removes `remove` from the beginning of a string, if it is there, ignoring case.
///
/// # Examples
///
/// ```
/// use rust_string_utils::remove_start_ignore_case;
/// assert_eq!(remove_start_ignore_case("www.domain.com", "WWW."), "domain.com");
/// assert_eq!(remove_start_ignore_case("domain.com", "www."), "domain.com");
/// ```
pub fn remove_start_ignore_case(text: &str, remove: &str) -> String {
    let start = prefix_len_ignore_case(text, remove).unwrap_or(0);
    text[start..].to_string()
}

/// Removes `remove` from the end of a string, if it is there, ignoring case.
///
/// # Examples
///
/// ```
/// use rust_string_utils::remove_end_ignore_case;
/// assert_eq!(remove_end_ignore_case("www.domain.com", ".COM"), "www.domain");
/// assert_eq!(remove_end_ignore_case("www.domain.com", "domain"), "www.domain.com");
/// ```
pub fn remove_end_ignore_case(text: &str, remove: &str) -> String {
    let end = suffix_start_ignore_case(text, remove).unwrap_or(text.len());
    text[..end].to_string()
}

/// Removes all occurrences of a character from a string.
///
/// # Examples
///
/// ```
/// use rust_string_utils::remove_char;
/// assert_eq!(remove_char("queued", 'u'), "qeed");
/// assert_eq!(remove_char("queued", 'z'), "queued");
/// ```
pub fn remove_char(text: &str, remove: char) -> String {
    text.chars().filter(|&c| c != remove).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_remove_start() {
        assert_eq!(remove_start("", "www."), "");
        assert_eq!(remove_start("www.domain.com", "www."), "domain.com");
        assert_eq!(remove_start("domain.com", "www."), "domain.com");
        assert_eq!(remove_start("www.domain.com", "domain"), "www.domain.com");
        assert_eq!(remove_start("abc", ""), "abc");
    }

    #[test]
    fn test_remove_end() {
        assert_eq!(remove_end("", ".com"), "");
        assert_eq!(remove_end("www.domain.com", ".com."), "www.domain.com");
        assert_eq!(remove_end("www.domain.com", ".com"), "www.domain");
        assert_eq!(remove_end("www.domain.com", "domain"), "www.domain.com");
        assert_eq!(remove_end("abc", ""), "abc");
    }

    #[test]
    fn test_remove_start_ignore_case() {
        assert_eq!(remove_start_ignore_case("", "www."), "");
        assert_eq!(
            remove_start_ignore_case("www.domain.com", "www."),
            "domain.com"
        );
        assert_eq!(
            remove_start_ignore_case("www.domain.com", "WWW."),
            "domain.com"
        );
        assert_eq!(remove_start_ignore_case("domain.com", "www."), "domain.com");
        assert_eq!(
            remove_start_ignore_case("www.domain.com", "domain"),
            "www.domain.com"
        );
        assert_eq!(remove_start_ignore_case("abc", ""), "abc");
        assert_eq!(remove_start_ignore_case("École", "éc"), "ole");
    }

    #[test]
    fn test_remove_end_ignore_case() {
        assert_eq!(remove_end_ignore_case("", ".com"), "");
        assert_eq!(
            remove_end_ignore_case("www.domain.com", ".com."),
            "www.domain.com"
        );
        assert_eq!(
            remove_end_ignore_case("www.domain.com", ".com"),
            "www.domain"
        );
        assert_eq!(
            remove_end_ignore_case("www.domain.com", "domain"),
            "www.domain.com"
        );
        assert_eq!(
            remove_end_ignore_case("www.domain.com", ".COM"),
            "www.domain"
        );
        assert_eq!(
            remove_end_ignore_case("www.domain.COM", ".com"),
            "www.domain"
        );
        assert_eq!(remove_end_ignore_case("abc", ""), "abc");
    }

    #[test]
    fn test_remove_char() {
        assert_eq!(remove_char("", 'u'), "");
        assert_eq!(remove_char("queued", 'u'), "qeed");
        assert_eq!(remove_char("queued", 'z'), "queued");
    }
}
