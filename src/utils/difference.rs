/// Returns the character index at which two strings begin to differ, or `None` when they are equal.
///
/// # Examples
///
/// ```
/// use rust_string_utils::index_of_difference;
/// assert_eq!(index_of_difference("i am a machine", "i am a robot"), Some(7));
/// assert_eq!(index_of_difference("abc", "abc"), None);
/// ```
pub fn index_of_difference(first: &str, second: &str) -> Option<usize> {
    if first == second {
        return None;
    }
    Some(common_prefix_len(first, second))
}

/// Returns the remainder of `second`, starting from where it differs from `first`.
///
/// # Examples
///
/// ```
/// use rust_string_utils::difference;
/// assert_eq!(difference("i am a machine", "i am a robot"), "robot");
/// assert_eq!(difference("abc", "abc"), "");
/// ```
pub fn difference(first: &str, second: &str) -> String {
    second
        .chars()
        .skip(common_prefix_len(first, second))
        .collect()
}

/// Returns the initial sequence of characters that is common to all of the strings.
///
/// # Examples
///
/// ```
/// use rust_string_utils::get_common_prefix;
/// assert_eq!(get_common_prefix(&["i am a machine", "i am a robot"]), "i am a ");
/// assert_eq!(get_common_prefix(&["abc", "xyz"]), "");
/// ```
pub fn get_common_prefix(values: &[&str]) -> String {
    let Some((first, rest)) = values.split_first() else {
        return String::new();
    };
    let len = rest
        .iter()
        .map(|value| common_prefix_len(first, value))
        .min()
        .unwrap_or(usize::MAX);
    first.chars().take(len).collect()
}

/// Returns the numeric characters of a string, in order.
///
/// # Examples
///
/// ```
/// use rust_string_utils::get_digits;
/// assert_eq!(get_digits("(541) 754-3010"), "5417543010");
/// assert_eq!(get_digits("abc"), "");
/// ```
pub fn get_digits(text: &str) -> String {
    text.chars().filter(|c| c.is_numeric()).collect()
}

fn common_prefix_len(first: &str, second: &str) -> usize {
    first
        .chars()
        .zip(second.chars())
        .take_while(|(a, b)| a == b)
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_index_of_difference() {
        assert_eq!(index_of_difference("", ""), None);
        assert_eq!(index_of_difference("", "abc"), Some(0));
        assert_eq!(index_of_difference("abc", ""), Some(0));
        assert_eq!(index_of_difference("abc", "abc"), None);
        assert_eq!(index_of_difference("ab", "abxyz"), Some(2));
        assert_eq!(index_of_difference("abcde", "abxyz"), Some(2));
        assert_eq!(index_of_difference("abcde", "xyz"), Some(0));
        assert_eq!(index_of_difference("héllo", "hélas"), Some(3));
    }

    #[test]
    fn test_difference() {
        assert_eq!(difference("", ""), "");
        assert_eq!(difference("", "abc"), "abc");
        assert_eq!(difference("abc", ""), "");
        assert_eq!(difference("abc", "abc"), "");
        assert_eq!(difference("abc", "ab"), "");
        assert_eq!(difference("ab", "abxyz"), "xyz");
        assert_eq!(difference("abcde", "abxyz"), "xyz");
        assert_eq!(difference("abcde", "xyz"), "xyz");
    }

    #[test]
    fn test_get_common_prefix() {
        assert_eq!(get_common_prefix(&[]), "");
        assert_eq!(get_common_prefix(&["abc"]), "abc");
        assert_eq!(get_common_prefix(&["", "abc"]), "");
        assert_eq!(get_common_prefix(&["abc", "abc"]), "abc");
        assert_eq!(get_common_prefix(&["abcde", "abxyz"]), "ab");
        assert_eq!(get_common_prefix(&["abcde", "xyz"]), "");
        assert_eq!(
            get_common_prefix(&["i am a machine", "i am a robot", "i am"]),
            "i am"
        );
    }

    #[test]
    fn test_get_digits() {
        assert_eq!(get_digits(""), "");
        assert_eq!(get_digits("abc"), "");
        assert_eq!(get_digits("1000$"), "1000");
        assert_eq!(get_digits("1123~45"), "112345");
        assert_eq!(get_digits("(541) 754-3010"), "5417543010");
        assert_eq!(
            get_digits("\u{0967}\u{0968}\u{0969}"),
            "\u{0967}\u{0968}\u{0969}"
        );
    }
}
