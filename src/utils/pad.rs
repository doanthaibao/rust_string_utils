/// Left pads a string to `size` characters by repeating `pad_str`. An empty `pad_str` pads with spaces.
///
/// # Examples
///
/// ```
/// use rust_string_utils::left_pad;
/// assert_eq!(left_pad("bat", 5, "z"), "zzbat");
/// assert_eq!(left_pad("bat", 8, "yz"), "yzyzybat");
/// ```
pub fn left_pad(text: &str, size: usize, pad_str: &str) -> String {
    let pads = size.saturating_sub(text.chars().count());
    format!("{}{}", padding(pad_str, pads), text)
}

/// Right pads a string to `size` characters by repeating `pad_str`. An empty `pad_str` pads with spaces.
///
/// # Examples
///
/// ```
/// use rust_string_utils::right_pad;
/// assert_eq!(right_pad("bat", 5, "z"), "batzz");
/// assert_eq!(right_pad("bat", 8, "yz"), "batyzyzy");
/// ```
pub fn right_pad(text: &str, size: usize, pad_str: &str) -> String {
    let pads = size.saturating_sub(text.chars().count());
    format!("{}{}", text, padding(pad_str, pads))
}

/// Centers a string in a field of `size` characters by repeating `pad_str` on both sides.
/// An empty `pad_str` pads with spaces.
///
/// # Examples
///
/// ```
/// use rust_string_utils::center;
/// assert_eq!(center("ab", 4, " "), " ab ");
/// assert_eq!(center("a", 4, "yz"), "yayz");
/// ```
pub fn center(text: &str, size: usize, pad_str: &str) -> String {
    let len = text.chars().count();
    let pads = size.saturating_sub(len);
    let left_padded = left_pad(text, len + pads / 2, pad_str);
    right_pad(&left_padded, size, pad_str)
}

/// Repeats a string `count` times.
///
/// # Examples
///
/// ```
/// use rust_string_utils::repeat;
/// assert_eq!(repeat("ab", 3), "ababab");
/// assert_eq!(repeat("a", 0), "");
/// ```
pub fn repeat(text: &str, count: usize) -> String {
    text.repeat(count)
}

/// Repeats a string `count` times, placing `separator` between the repetitions.
///
/// # Examples
///
/// ```
/// use rust_string_utils::repeat_with_separator;
/// assert_eq!(repeat_with_separator("x", ", ", 3), "x, x, x");
/// assert_eq!(repeat_with_separator("x", ", ", 0), "");
/// ```
pub fn repeat_with_separator(text: &str, separator: &str, count: usize) -> String {
    vec![text; count].join(separator)
}

fn padding(pad_str: &str, count: usize) -> String {
    let pad_str = if pad_str.is_empty() { " " } else { pad_str };
    pad_str.chars().cycle().take(count).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_left_pad() {
        assert_eq!(left_pad("", 3, "z"), "zzz");
        assert_eq!(left_pad("bat", 3, "yz"), "bat");
        assert_eq!(left_pad("bat", 5, "yz"), "yzbat");
        assert_eq!(left_pad("bat", 8, "yz"), "yzyzybat");
        assert_eq!(left_pad("bat", 1, "yz"), "bat");
        assert_eq!(left_pad("bat", 5, ""), "  bat");
        assert_eq!(left_pad("é", 3, "ü"), "üüé");
    }

    #[test]
    fn test_right_pad() {
        assert_eq!(right_pad("", 3, "z"), "zzz");
        assert_eq!(right_pad("bat", 3, "yz"), "bat");
        assert_eq!(right_pad("bat", 5, "yz"), "batyz");
        assert_eq!(right_pad("bat", 8, "yz"), "batyzyzy");
        assert_eq!(right_pad("bat", 1, "yz"), "bat");
        assert_eq!(right_pad("bat", 5, ""), "bat  ");
    }

    #[test]
    fn test_center() {
        assert_eq!(center("", 4, " "), "    ");
        assert_eq!(center("ab", 0, " "), "ab");
        assert_eq!(center("ab", 4, " "), " ab ");
        assert_eq!(center("abcd", 2, " "), "abcd");
        assert_eq!(center("a", 4, " "), " a  ");
        assert_eq!(center("a", 4, "yz"), "yayz");
        assert_eq!(center("abc", 7, ""), "  abc  ");
    }

    #[test]
    fn test_repeat() {
        assert_eq!(repeat("", 0), "");
        assert_eq!(repeat("", 2), "");
        assert_eq!(repeat("a", 3), "aaa");
        assert_eq!(repeat("ab", 2), "abab");
        assert_eq!(repeat("a", 0), "");
        assert_eq!(repeat_with_separator("", "x", 3), "xx");
        assert_eq!(repeat_with_separator("?", ", ", 3), "?, ?, ?");
        assert_eq!(repeat_with_separator("?", "", 3), "???");
        assert_eq!(repeat_with_separator("?", ", ", 0), "");
    }
}
