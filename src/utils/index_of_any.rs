use crate::utils::text::{byte_index, char_index, find_ignore_case, rfind_ignore_case};

/// Finds the first character index at which any of the search strings occurs.
///
/// # Examples
///
/// ```
/// use rust_string_utils::index_of_any;
/// assert_eq!(index_of_any("zzabyycdxx", &["cd", "ab"]), Some(2));
/// assert_eq!(index_of_any("zzabyycdxx", &["mn", "op"]), None);
/// ```
pub fn index_of_any(text: &str, searches: &[&str]) -> Option<usize> {
    searches
        .iter()
        .filter_map(|search| text.find(search))
        .min()
        .map(|index| char_index(text, index))
}

/// Finds the last character index at which any of the search strings occurs.
///
/// # Examples
///
/// ```
/// use rust_string_utils::last_index_of_any;
/// assert_eq!(last_index_of_any("zzabyycdxx", &["ab", "cd"]), Some(6));
/// assert_eq!(last_index_of_any("zzabyycdxx", &["mn", "op"]), None);
/// ```
pub fn last_index_of_any(text: &str, searches: &[&str]) -> Option<usize> {
    searches
        .iter()
        .filter_map(|search| text.rfind(search))
        .max()
        .map(|index| char_index(text, index))
}

/// Finds the index of the first character that is one of `search_chars`.
///
/// # Examples
///
/// ```
/// use rust_string_utils::index_of_any_char;
/// assert_eq!(index_of_any_char("zzabyycdxx", "by"), Some(3));
/// assert_eq!(index_of_any_char("aba", "z"), None);
/// ```
pub fn index_of_any_char(text: &str, search_chars: &str) -> Option<usize> {
    text.chars().position(|c| search_chars.contains(c))
}

/// Finds the index of the first character that is not one of `search_chars`.
///
/// Returns `None` when `search_chars` is empty.
///
/// # Examples
///
/// ```
/// use rust_string_utils::index_of_any_but;
/// assert_eq!(index_of_any_but("zzabyycdxx", "za"), Some(3));
/// assert_eq!(index_of_any_but("aba", "ab"), None);
/// ```
pub fn index_of_any_but(text: &str, search_chars: &str) -> Option<usize> {
    if search_chars.is_empty() {
        return None;
    }
    text.chars().position(|c| !search_chars.contains(c))
}

/// Finds the character index of the first occurrence of `search`, ignoring case.
///
/// # Examples
///
/// ```
/// use rust_string_utils::index_of_ignore_case;
/// assert_eq!(index_of_ignore_case("aabaabaa", "B"), Some(2));
/// assert_eq!(index_of_ignore_case("aabaabaa", "c"), None);
/// ```
pub fn index_of_ignore_case(text: &str, search: &str) -> Option<usize> {
    index_of_ignore_case_from(text, search, 0)
}

/// Finds the character index of the first occurrence of `search` at or after `start`, ignoring case.
///
/// # Examples
///
/// ```
/// use rust_string_utils::index_of_ignore_case_from;
/// assert_eq!(index_of_ignore_case_from("aabaabaa", "B", 3), Some(5));
/// assert_eq!(index_of_ignore_case_from("aabaabaa", "B", 9), None);
/// ```
pub fn index_of_ignore_case_from(text: &str, search: &str, start: usize) -> Option<usize> {
    if start > text.chars().count() {
        return None;
    }
    find_ignore_case(text, search, byte_index(text, start))
        .map(|(index, _)| char_index(text, index))
}

/// Finds the character index of the last occurrence of `search`, ignoring case.
///
/// # Examples
///
/// ```
/// use rust_string_utils::last_index_of_ignore_case;
/// assert_eq!(last_index_of_ignore_case("aabaabaa", "B"), Some(5));
/// assert_eq!(last_index_of_ignore_case("aabaabaa", "c"), None);
/// ```
pub fn last_index_of_ignore_case(text: &str, search: &str) -> Option<usize> {
    rfind_ignore_case(text, search).map(|(index, _)| char_index(text, index))
}

/// Finds the character index of the n-th occurrence of `search`. Occurrences may overlap.
///
/// Returns `None` when `ordinal` is `0` or there are fewer than `ordinal` occurrences.
///
/// # Examples
///
/// ```
/// use rust_string_utils::ordinal_index_of;
/// assert_eq!(ordinal_index_of("aabaabaa", "b", 2), Some(5));
/// assert_eq!(ordinal_index_of("aaaaaaaa", "aa", 2), Some(1));
/// ```
pub fn ordinal_index_of(text: &str, search: &str, ordinal: usize) -> Option<usize> {
    match_starts(text, search).nth(ordinal.checked_sub(1)?)
}

/// Finds the character index of the n-th last occurrence of `search`. Occurrences may overlap.
///
/// Returns `None` when `ordinal` is `0` or there are fewer than `ordinal` occurrences.
///
/// # Examples
///
/// ```
/// use rust_string_utils::last_ordinal_index_of;
/// assert_eq!(last_ordinal_index_of("aabaabaa", "b", 2), Some(2));
/// assert_eq!(last_ordinal_index_of("aabaabaa", "b", 3), None);
/// ```
pub fn last_ordinal_index_of(text: &str, search: &str, ordinal: usize) -> Option<usize> {
    let starts: Vec<usize> = match_starts(text, search).collect();
    starts.into_iter().rev().nth(ordinal.checked_sub(1)?)
}

fn match_starts<'a>(text: &'a str, search: &'a str) -> impl Iterator<Item = usize> + 'a {
    text.char_indices()
        .map(|(index, _)| index)
        .chain(std::iter::once(text.len()))
        .enumerate()
        .filter(move |&(_, index)| text[index..].starts_with(search))
        .map(|(position, _)| position)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_index_of_any() {
        assert_eq!(index_of_any("", &[]), None);
        assert_eq!(index_of_any("zzabyycdxx", &[]), None);
        assert_eq!(index_of_any("zzabyycdxx", &["ab", "cd"]), Some(2));
        assert_eq!(index_of_any("zzabyycdxx", &["cd", "ab"]), Some(2));
        assert_eq!(index_of_any("zzabyycdxx", &["mn", "op"]), None);
        assert_eq!(index_of_any("zzabyycdxx", &["zab", "aby"]), Some(1));
        assert_eq!(index_of_any("zzabyycdxx", &[""]), Some(0));
        assert_eq!(index_of_any("", &[""]), Some(0));
        assert_eq!(index_of_any("", &["a"]), None);
        assert_eq!(index_of_any("ééab", &["ab"]), Some(2));
    }

    #[test]
    fn test_last_index_of_any() {
        assert_eq!(last_index_of_any("", &[]), None);
        assert_eq!(last_index_of_any("zzabyycdxx", &["ab", "cd"]), Some(6));
        assert_eq!(last_index_of_any("zzabyycdxx", &["cd", "ab"]), Some(6));
        assert_eq!(last_index_of_any("zzabyycdxx", &["mn", "op"]), None);
        assert_eq!(last_index_of_any("zzabyycdxx", &["mn", ""]), Some(10));
    }

    #[test]
    fn test_index_of_any_char() {
        assert_eq!(index_of_any_char("", "abc"), None);
        assert_eq!(index_of_any_char("abc", ""), None);
        assert_eq!(index_of_any_char("zzabyycdxx", "za"), Some(0));
        assert_eq!(index_of_any_char("zzabyycdxx", "by"), Some(3));
        assert_eq!(index_of_any_char("aba", "z"), None);
    }

    #[test]
    fn test_index_of_any_but() {
        assert_eq!(index_of_any_but("", "abc"), None);
        assert_eq!(index_of_any_but("abc", ""), None);
        assert_eq!(index_of_any_but("zzabyycdxx", "za"), Some(3));
        assert_eq!(index_of_any_but("zzabyycdxx", ""), None);
        assert_eq!(index_of_any_but("aba", "ab"), None);
    }

    #[test]
    fn test_index_of_ignore_case() {
        assert_eq!(index_of_ignore_case("", ""), Some(0));
        assert_eq!(index_of_ignore_case("aabaabaa", "a"), Some(0));
        assert_eq!(index_of_ignore_case("aabaabaa", "B"), Some(2));
        assert_eq!(index_of_ignore_case("aabaabaa", "AB"), Some(1));
        assert_eq!(index_of_ignore_case("aabaabaa", "c"), None);
        assert_eq!(index_of_ignore_case_from("aabaabaa", "A", 0), Some(0));
        assert_eq!(index_of_ignore_case_from("aabaabaa", "B", 0), Some(2));
        assert_eq!(index_of_ignore_case_from("aabaabaa", "B", 3), Some(5));
        assert_eq!(index_of_ignore_case_from("aabaabaa", "B", 9), None);
        assert_eq!(index_of_ignore_case_from("aabaabaa", "", 2), Some(2));
        assert_eq!(index_of_ignore_case_from("abc", "", 3), Some(3));
        assert_eq!(index_of_ignore_case_from("abc", "", 9), None);
        assert_eq!(index_of_ignore_case_from("ééAB", "ab", 1), Some(2));
    }

    #[test]
    fn test_last_index_of_ignore_case() {
        assert_eq!(last_index_of_ignore_case("", ""), Some(0));
        assert_eq!(last_index_of_ignore_case("aabaabaa", "A"), Some(7));
        assert_eq!(last_index_of_ignore_case("aabaabaa", "B"), Some(5));
        assert_eq!(last_index_of_ignore_case("aabaabaa", "AB"), Some(4));
        assert_eq!(last_index_of_ignore_case("aabaabaa", "c"), None);
    }

    #[test]
    fn test_ordinal_index_of() {
        assert_eq!(ordinal_index_of("", "", 1), Some(0));
        assert_eq!(ordinal_index_of("aabaabaa", "a", 0), None);
        assert_eq!(ordinal_index_of("aabaabaa", "a", 1), Some(0));
        assert_eq!(ordinal_index_of("aabaabaa", "a", 2), Some(1));
        assert_eq!(ordinal_index_of("aabaabaa", "b", 1), Some(2));
        assert_eq!(ordinal_index_of("aabaabaa", "b", 2), Some(5));
        assert_eq!(ordinal_index_of("aabaabaa", "ab", 1), Some(1));
        assert_eq!(ordinal_index_of("aabaabaa", "ab", 2), Some(4));
        assert_eq!(ordinal_index_of("aabaabaa", "b", 3), None);
        assert_eq!(ordinal_index_of("aabaabaa", "", 1), Some(0));
        assert_eq!(ordinal_index_of("aaaaaaaa", "aa", 2), Some(1));
    }

    #[test]
    fn test_last_ordinal_index_of() {
        assert_eq!(last_ordinal_index_of("", "", 1), Some(0));
        assert_eq!(last_ordinal_index_of("aabaabaa", "a", 0), None);
        assert_eq!(last_ordinal_index_of("aabaabaa", "a", 1), Some(7));
        assert_eq!(last_ordinal_index_of("aabaabaa", "a", 2), Some(6));
        assert_eq!(last_ordinal_index_of("aabaabaa", "b", 1), Some(5));
        assert_eq!(last_ordinal_index_of("aabaabaa", "b", 2), Some(2));
        assert_eq!(last_ordinal_index_of("aabaabaa", "ab", 1), Some(4));
        assert_eq!(last_ordinal_index_of("aabaabaa", "ab", 2), Some(1));
        assert_eq!(last_ordinal_index_of("aabaabaa", "b", 3), None);
        assert_eq!(last_ordinal_index_of("aabaabaa", "", 1), Some(8));
    }
}
