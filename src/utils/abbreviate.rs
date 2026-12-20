use crate::utils::error::StringUtilsError;

const ELLIPSIS: &str = "...";

/// Abbreviates a string to at most `max_width` characters, ending it with `...`.
///
/// Returns an error when `max_width` is smaller than 4.
///
/// # Examples
///
/// ```
/// use rust_string_utils::abbreviate;
/// assert_eq!(abbreviate("abcdefg", 6).unwrap(), "abc...");
/// assert_eq!(abbreviate("abcdefg", 7).unwrap(), "abcdefg");
/// assert!(abbreviate("abcdefg", 3).is_err());
/// ```
pub fn abbreviate(text: &str, max_width: usize) -> Result<String, StringUtilsError> {
    abbreviate_with_marker_and_offset(text, ELLIPSIS, 0, max_width)
}

/// Abbreviates a string with `...`, keeping the character at `offset` visible.
///
/// # Examples
///
/// ```
/// use rust_string_utils::abbreviate_with_offset;
/// assert_eq!(abbreviate_with_offset("abcdefghijklmno", 5, 10).unwrap(), "...fghi...");
/// assert_eq!(abbreviate_with_offset("abcdefghijklmno", 12, 10).unwrap(), "...ijklmno");
/// ```
pub fn abbreviate_with_offset(
    text: &str,
    offset: usize,
    max_width: usize,
) -> Result<String, StringUtilsError> {
    abbreviate_with_marker_and_offset(text, ELLIPSIS, offset, max_width)
}

/// Abbreviates a string to at most `max_width` characters, ending it with `marker`.
///
/// # Examples
///
/// ```
/// use rust_string_utils::abbreviate_with_marker;
/// assert_eq!(abbreviate_with_marker("abcdefg", "..", 4).unwrap(), "ab..");
/// assert_eq!(abbreviate_with_marker("abcdefg", "", 4).unwrap(), "abcd");
/// ```
pub fn abbreviate_with_marker(
    text: &str,
    marker: &str,
    max_width: usize,
) -> Result<String, StringUtilsError> {
    abbreviate_with_marker_and_offset(text, marker, 0, max_width)
}

/// Abbreviates a string with `marker`, keeping the character at `offset` visible.
///
/// Widths and offsets are counted in characters. Returns an error when `max_width`
/// cannot hold the marker (twice, when both ends are cut) and one character.
///
/// # Examples
///
/// ```
/// use rust_string_utils::abbreviate_with_marker_and_offset;
/// assert_eq!(
///     abbreviate_with_marker_and_offset("abcdefghijklmno", "---", 5, 10).unwrap(),
///     "---fghi---"
/// );
/// ```
pub fn abbreviate_with_marker_and_offset(
    text: &str,
    marker: &str,
    offset: usize,
    max_width: usize,
) -> Result<String, StringUtilsError> {
    let chars: Vec<char> = text.chars().collect();
    if !chars.is_empty() && marker.is_empty() && max_width > 0 {
        return Ok(chars.iter().take(max_width).collect());
    }
    if chars.is_empty() || marker.is_empty() {
        return Ok(text.to_string());
    }
    let marker_len = marker.chars().count();
    if max_width < marker_len + 1 {
        return Err(StringUtilsError::AbbreviationWidthTooSmall {
            min_width: marker_len + 1,
        });
    }
    let len = chars.len();
    if len <= max_width {
        return Ok(text.to_string());
    }
    let keep = max_width - marker_len;
    let offset = if len - offset.min(len) < keep {
        len - keep
    } else {
        offset
    };
    if offset <= marker_len + 1 {
        let head: String = chars[..keep].iter().collect();
        return Ok(format!("{}{}", head, marker));
    }
    if max_width < 2 * marker_len + 1 {
        return Err(StringUtilsError::AbbreviationWidthTooSmall {
            min_width: 2 * marker_len + 1,
        });
    }
    if offset + keep < len {
        let middle: String = chars[offset..offset + keep - marker_len].iter().collect();
        return Ok(format!("{}{}{}", marker, middle, marker));
    }
    let tail: String = chars[len - keep..].iter().collect();
    Ok(format!("{}{}", marker, tail))
}

/// Abbreviates a string to `length` characters by replacing its middle with `middle`.
///
/// The string is returned unchanged when either argument is empty, when it already
/// fits, or when `length` cannot hold `middle` plus one character on each side.
///
/// # Examples
///
/// ```
/// use rust_string_utils::abbreviate_middle;
/// assert_eq!(abbreviate_middle("abcdef", ".", 4), "ab.f");
/// assert_eq!(abbreviate_middle("abc", ".", 3), "abc");
/// ```
pub fn abbreviate_middle(text: &str, middle: &str, length: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    let middle_len = middle.chars().count();
    if chars.is_empty() || middle.is_empty() || length >= chars.len() || length < middle_len + 2 {
        return text.to_string();
    }
    let target = length - middle_len;
    let head: String = chars[..target / 2 + target % 2].iter().collect();
    let tail: String = chars[chars.len() - target / 2..].iter().collect();
    format!("{}{}{}", head, middle, tail)
}

/// Truncates a string to at most `max_width` characters.
///
/// # Examples
///
/// ```
/// use rust_string_utils::truncate;
/// assert_eq!(truncate("abcdefg", 4), "abcd");
/// assert_eq!(truncate("abcdefg", 8), "abcdefg");
/// ```
pub fn truncate(text: &str, max_width: usize) -> String {
    truncate_from(text, 0, max_width)
}

/// Truncates a string to at most `max_width` characters, starting at character `offset`.
///
/// # Examples
///
/// ```
/// use rust_string_utils::truncate_from;
/// assert_eq!(truncate_from("abcdefghijklmno", 5, 3), "fgh");
/// assert_eq!(truncate_from("abcdefghij", 20, 3), "");
/// ```
pub fn truncate_from(text: &str, offset: usize, max_width: usize) -> String {
    text.chars().skip(offset).take(max_width).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_abbreviate() {
        assert_eq!(abbreviate("", 4).unwrap(), "");
        assert_eq!(abbreviate("abcdefg", 6).unwrap(), "abc...");
        assert_eq!(abbreviate("abcdefg", 7).unwrap(), "abcdefg");
        assert_eq!(abbreviate("abcdefg", 8).unwrap(), "abcdefg");
        assert_eq!(abbreviate("abcdefg", 4).unwrap(), "a...");
        assert_eq!(
            abbreviate("abcdefg", 3),
            Err(StringUtilsError::AbbreviationWidthTooSmall { min_width: 4 })
        );
        assert_eq!(abbreviate("héllo wörld", 8).unwrap(), "héllo...");
    }

    #[test]
    fn test_abbreviate_with_offset() {
        assert_eq!(
            abbreviate_with_offset("abcdefghijklmno", 0, 10).unwrap(),
            "abcdefg..."
        );
        assert_eq!(
            abbreviate_with_offset("abcdefghijklmno", 4, 10).unwrap(),
            "abcdefg..."
        );
        assert_eq!(
            abbreviate_with_offset("abcdefghijklmno", 5, 10).unwrap(),
            "...fghi..."
        );
        assert_eq!(
            abbreviate_with_offset("abcdefghijklmno", 8, 10).unwrap(),
            "...ijklmno"
        );
        assert_eq!(
            abbreviate_with_offset("abcdefghijklmno", 12, 10).unwrap(),
            "...ijklmno"
        );
        assert_eq!(
            abbreviate_with_offset("abcdefghijklmno", 99, 10).unwrap(),
            "...ijklmno"
        );
        assert_eq!(
            abbreviate_with_offset("abcdefghij", 5, 6),
            Err(StringUtilsError::AbbreviationWidthTooSmall { min_width: 7 })
        );
    }

    #[test]
    fn test_abbreviate_with_marker() {
        assert_eq!(abbreviate_with_marker("", "...", 4).unwrap(), "");
        assert_eq!(abbreviate_with_marker("abcdefg", "", 4).unwrap(), "abcd");
        assert_eq!(abbreviate_with_marker("abcdefg", "", 0).unwrap(), "abcdefg");
        assert_eq!(abbreviate_with_marker("abcdefg", ".", 5).unwrap(), "abcd.");
        assert_eq!(
            abbreviate_with_marker("abcdefg", ".", 7).unwrap(),
            "abcdefg"
        );
        assert_eq!(abbreviate_with_marker("abcdefg", "..", 4).unwrap(), "ab..");
        assert_eq!(abbreviate_with_marker("abcdefg", "..", 3).unwrap(), "a..");
        assert_eq!(
            abbreviate_with_marker("abcdefg", "..", 2),
            Err(StringUtilsError::AbbreviationWidthTooSmall { min_width: 3 })
        );
        assert_eq!(
            abbreviate_with_marker_and_offset("abcdefghijklmno", "---", 5, 10).unwrap(),
            "---fghi---"
        );
    }

    #[test]
    fn test_abbreviate_middle() {
        assert_eq!(abbreviate_middle("", ".", 4), "");
        assert_eq!(abbreviate_middle("abc", "", 2), "abc");
        assert_eq!(abbreviate_middle("abc", ".", 0), "abc");
        assert_eq!(abbreviate_middle("abc", ".", 3), "abc");
        assert_eq!(abbreviate_middle("abcdef", ".", 2), "abcdef");
        assert_eq!(abbreviate_middle("abcdef", ".", 4), "ab.f");
        assert_eq!(abbreviate_middle("abcdefghij", "...", 7), "ab...ij");
    }

    #[test]
    fn test_truncate() {
        assert_eq!(truncate("", 4), "");
        assert_eq!(truncate("abcdefg", 0), "");
        assert_eq!(truncate("abcdefg", 4), "abcd");
        assert_eq!(truncate("abcdefg", 7), "abcdefg");
        assert_eq!(truncate("abcdefg", 8), "abcdefg");
        assert_eq!(truncate_from("abcdefghijklmno", 0, 10), "abcdefghij");
        assert_eq!(truncate_from("abcdefghijklmno", 5, 3), "fgh");
        assert_eq!(truncate_from("abcdefghijklmno", 13, 5), "no");
        assert_eq!(truncate_from("abcdefghij", 20, 3), "");
    }
}
