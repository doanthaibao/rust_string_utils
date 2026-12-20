/// Counts the number of occurrences of a specific character in a given text.
///
/// # Arguments
///
/// * `text` - The string in which to count occurrences of the character.
/// * `search_char` - The character to count within the text.
///
/// # Returns
///
/// The number of times the `search_char` appears in the `text`.
///
/// # Examples
///
/// ```
/// use rust_string_utils::count_matches;
/// let count = count_matches(&String::from("hello world"), 'o');
/// assert_eq!(count, 2);
/// ```
pub fn count_matches(text: &String, search_char: char) -> usize {
    text.chars().filter(|&c| c == search_char).count()
}

/// Counts the non-overlapping occurrences of a substring in a given text.
///
/// # Examples
///
/// ```
/// use rust_string_utils::count_matches_str;
/// assert_eq!(count_matches_str("abba", "ab"), 1);
/// assert_eq!(count_matches_str("aaaa", "aa"), 2);
/// assert_eq!(count_matches_str("abba", ""), 0);
/// ```
pub fn count_matches_str(text: &str, search: &str) -> usize {
    if search.is_empty() {
        return 0;
    }
    text.matches(search).count()
}

#[cfg(test)]
mod tests {
    use crate::count_matches;
    #[test]
    fn should_count_matches() {
        let result = count_matches(&String::from("hello"), 'o');
        assert_eq!(1, result);
        let result2 = count_matches(&String::from("hello world world"), 'o');
        assert_eq!(3, result2);
    }

    #[test]
    fn should_count_matches_str() {
        use crate::count_matches_str;
        assert_eq!(count_matches_str("", "a"), 0);
        assert_eq!(count_matches_str("abba", ""), 0);
        assert_eq!(count_matches_str("abba", "a"), 2);
        assert_eq!(count_matches_str("abba", "ab"), 1);
        assert_eq!(count_matches_str("abba", "xxx"), 0);
        assert_eq!(count_matches_str("ababa", "aba"), 1);
    }
}
