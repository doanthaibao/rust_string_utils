/// Returns the characters from `start` up to, but not including, `end`.
///
/// Positions are counted in characters. A negative position counts back from the end
/// of the string, and positions outside the string are clamped to it.
///
/// # Examples
///
/// ```
/// use rust_string_utils::substring;
/// assert_eq!(substring("abc", 0, 2), "ab");
/// assert_eq!(substring("abc", -2, -1), "b");
/// assert_eq!(substring("abc", 2, 0), "");
/// ```
pub fn substring(text: &str, start: isize, end: isize) -> String {
    let chars: Vec<char> = text.chars().collect();
    let start = resolve_position(start, chars.len());
    let end = resolve_position(end, chars.len());
    if start > end {
        return String::new();
    }
    chars[start..end].iter().collect()
}

/// Returns the characters from `start` to the end of the string.
///
/// A negative position counts back from the end of the string.
///
/// # Examples
///
/// ```
/// use rust_string_utils::substring_from;
/// assert_eq!(substring_from("abc", 1), "bc");
/// assert_eq!(substring_from("abc", -2), "bc");
/// ```
pub fn substring_from(text: &str, start: isize) -> String {
    substring(text, start, isize::MAX)
}

fn resolve_position(position: isize, len: usize) -> usize {
    if position < 0 {
        len.saturating_sub(position.unsigned_abs())
    } else {
        position.unsigned_abs().min(len)
    }
}

/// Returns the leftmost `len` characters of a string.
///
/// # Examples
///
/// ```
/// use rust_string_utils::left;
/// assert_eq!(left("abc", 2), "ab");
/// assert_eq!(left("abc", 4), "abc");
/// ```
pub fn left(text: &str, len: usize) -> String {
    text.chars().take(len).collect()
}

/// Returns the rightmost `len` characters of a string.
///
/// # Examples
///
/// ```
/// use rust_string_utils::right;
/// assert_eq!(right("abc", 2), "bc");
/// assert_eq!(right("abc", 4), "abc");
/// ```
pub fn right(text: &str, len: usize) -> String {
    let skip = text.chars().count().saturating_sub(len);
    text.chars().skip(skip).collect()
}

/// Returns `len` characters from the middle of a string, starting at character `pos`.
///
/// # Examples
///
/// ```
/// use rust_string_utils::mid;
/// assert_eq!(mid("abc", 1, 1), "b");
/// assert_eq!(mid("abc", 2, 4), "c");
/// ```
pub fn mid(text: &str, pos: usize, len: usize) -> String {
    text.chars().skip(pos).take(len).collect()
}

/// Returns the part of a string before the first occurrence of `separator`.
///
/// The whole string is returned when `separator` is not found.
///
/// # Examples
///
/// ```
/// use rust_string_utils::substring_before;
/// assert_eq!(substring_before("abcba", "b"), "a");
/// assert_eq!(substring_before("abc", "d"), "abc");
/// ```
pub fn substring_before(text: &str, separator: &str) -> String {
    let end = text.find(separator).unwrap_or(text.len());
    text[..end].to_string()
}

/// Returns the part of a string after the first occurrence of `separator`.
///
/// An empty string is returned when `separator` is not found.
///
/// # Examples
///
/// ```
/// use rust_string_utils::substring_after;
/// assert_eq!(substring_after("abcba", "b"), "cba");
/// assert_eq!(substring_after("abc", "d"), "");
/// ```
pub fn substring_after(text: &str, separator: &str) -> String {
    text.find(separator)
        .map(|index| text[index + separator.len()..].to_string())
        .unwrap_or_default()
}

/// Returns the part of a string before the last occurrence of `separator`.
///
/// The whole string is returned when `separator` is empty or not found.
///
/// # Examples
///
/// ```
/// use rust_string_utils::substring_before_last;
/// assert_eq!(substring_before_last("abcba", "b"), "abc");
/// assert_eq!(substring_before_last("abc", "d"), "abc");
/// ```
pub fn substring_before_last(text: &str, separator: &str) -> String {
    let end = text.rfind(separator).unwrap_or(text.len());
    text[..end].to_string()
}

/// Returns the part of a string after the last occurrence of `separator`.
///
/// An empty string is returned when `separator` is empty or not found.
///
/// # Examples
///
/// ```
/// use rust_string_utils::substring_after_last;
/// assert_eq!(substring_after_last("abcba", "b"), "a");
/// assert_eq!(substring_after_last("abc", "d"), "");
/// ```
pub fn substring_after_last(text: &str, separator: &str) -> String {
    text.rfind(separator)
        .map(|index| text[index + separator.len()..].to_string())
        .unwrap_or_default()
}

/// Returns the text between the first occurrence of `open` and the next occurrence of `close`.
///
/// # Examples
///
/// ```
/// use rust_string_utils::substring_between;
/// assert_eq!(substring_between("yabczyabcz", "y", "z"), Some("abc".to_string()));
/// assert_eq!(substring_between("wx[b]yz", "[", ")"), None);
/// ```
pub fn substring_between(text: &str, open: &str, close: &str) -> Option<String> {
    let start = text.find(open)? + open.len();
    let len = text[start..].find(close)?;
    Some(text[start..start + len].to_string())
}

/// Returns every text that is enclosed between `open` and `close`.
///
/// Nothing is returned when `open` or `close` is empty.
///
/// # Examples
///
/// ```
/// use rust_string_utils::substrings_between;
/// assert_eq!(substrings_between("[a][b][c]", "[", "]"), vec!["a", "b", "c"]);
/// ```
pub fn substrings_between(text: &str, open: &str, close: &str) -> Vec<String> {
    let mut result = Vec::new();
    if open.is_empty() || close.is_empty() {
        return result;
    }
    let mut rest = text;
    while let Some(start) = rest.find(open) {
        let after_open = &rest[start + open.len()..];
        let Some(len) = after_open.find(close) else {
            break;
        };
        result.push(after_open[..len].to_string());
        rest = &after_open[len + close.len()..];
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_substring() {
        assert_eq!(substring("", 0, 2), "");
        assert_eq!(substring("abc", 0, 2), "ab");
        assert_eq!(substring("abc", 2, 0), "");
        assert_eq!(substring("abc", 2, 4), "c");
        assert_eq!(substring("abc", 4, 6), "");
        assert_eq!(substring("abc", 2, 2), "");
        assert_eq!(substring("abc", -2, -1), "b");
        assert_eq!(substring("abc", -4, 2), "ab");
        assert_eq!(substring("abc", isize::MIN, isize::MAX), "abc");
        assert_eq!(substring("héllo", 1, 3), "él");
    }

    #[test]
    fn test_substring_from() {
        assert_eq!(substring_from("", 0), "");
        assert_eq!(substring_from("abc", 0), "abc");
        assert_eq!(substring_from("abc", 2), "c");
        assert_eq!(substring_from("abc", 4), "");
        assert_eq!(substring_from("abc", -2), "bc");
        assert_eq!(substring_from("abc", -4), "abc");
    }

    #[test]
    fn test_left_right_mid() {
        assert_eq!(left("", 2), "");
        assert_eq!(left("abc", 0), "");
        assert_eq!(left("abc", 2), "ab");
        assert_eq!(left("abc", 4), "abc");
        assert_eq!(right("", 2), "");
        assert_eq!(right("abc", 0), "");
        assert_eq!(right("abc", 2), "bc");
        assert_eq!(right("abc", 4), "abc");
        assert_eq!(mid("", 0, 2), "");
        assert_eq!(mid("abc", 0, 2), "ab");
        assert_eq!(mid("abc", 0, 4), "abc");
        assert_eq!(mid("abc", 2, 4), "c");
        assert_eq!(mid("abc", 4, 2), "");
        assert_eq!(right("héllo", 4), "éllo");
    }

    #[test]
    fn test_substring_before() {
        assert_eq!(substring_before("", "a"), "");
        assert_eq!(substring_before("abc", "a"), "");
        assert_eq!(substring_before("abcba", "b"), "a");
        assert_eq!(substring_before("abc", "c"), "ab");
        assert_eq!(substring_before("abc", "d"), "abc");
        assert_eq!(substring_before("abc", ""), "");
    }

    #[test]
    fn test_substring_after() {
        assert_eq!(substring_after("", "a"), "");
        assert_eq!(substring_after("abc", "a"), "bc");
        assert_eq!(substring_after("abcba", "b"), "cba");
        assert_eq!(substring_after("abc", "c"), "");
        assert_eq!(substring_after("abc", "d"), "");
        assert_eq!(substring_after("abc", ""), "abc");
    }

    #[test]
    fn test_substring_before_last() {
        assert_eq!(substring_before_last("", "a"), "");
        assert_eq!(substring_before_last("abcba", "b"), "abc");
        assert_eq!(substring_before_last("abc", "c"), "ab");
        assert_eq!(substring_before_last("a", "a"), "");
        assert_eq!(substring_before_last("a", "z"), "a");
        assert_eq!(substring_before_last("a", ""), "a");
    }

    #[test]
    fn test_substring_after_last() {
        assert_eq!(substring_after_last("", "a"), "");
        assert_eq!(substring_after_last("abc", "a"), "bc");
        assert_eq!(substring_after_last("abcba", "b"), "a");
        assert_eq!(substring_after_last("abc", "c"), "");
        assert_eq!(substring_after_last("a", "a"), "");
        assert_eq!(substring_after_last("a", "z"), "");
        assert_eq!(substring_after_last("a", ""), "");
    }

    #[test]
    fn test_substring_between() {
        assert_eq!(
            substring_between("wx[b]yz", "[", "]"),
            Some("b".to_string())
        );
        assert_eq!(substring_between("", "", ""), Some(String::new()));
        assert_eq!(substring_between("", "", "]"), None);
        assert_eq!(substring_between("", "[", "]"), None);
        assert_eq!(substring_between("yabcz", "", ""), Some(String::new()));
        assert_eq!(
            substring_between("yabcz", "y", "z"),
            Some("abc".to_string())
        );
        assert_eq!(
            substring_between("yabczyabcz", "y", "z"),
            Some("abc".to_string())
        );
        assert_eq!(
            substring_between("tagabctag", "tag", "tag"),
            Some("abc".to_string())
        );
        assert_eq!(substring_between("wx[b]yz", "[", ")"), None);
    }

    #[test]
    fn test_substrings_between() {
        assert_eq!(
            substrings_between("[a][b][c]", "[", "]"),
            vec!["a", "b", "c"]
        );
        assert!(substrings_between("", "[", "]").is_empty());
        assert!(substrings_between("abc", "", "]").is_empty());
        assert!(substrings_between("abc", "[", "").is_empty());
        assert!(substrings_between("abc", "[", "]").is_empty());
        assert_eq!(substrings_between("[a][b", "[", "]"), vec!["a"]);
        assert_eq!(
            substrings_between("x<<a>>y<<b>>", "<<", ">>"),
            vec!["a", "b"]
        );
    }
}
