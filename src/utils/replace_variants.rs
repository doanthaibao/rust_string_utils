use crate::utils::error::StringUtilsError;
use crate::utils::text::find_ignore_case;

/// Replaces the first occurrence of `search` with `replacement`.
///
/// # Examples
///
/// ```
/// use rust_string_utils::replace_once;
/// assert_eq!(replace_once("aba", "a", "z"), "zba");
/// assert_eq!(replace_once("aba", "", "z"), "aba");
/// ```
pub fn replace_once(text: &str, search: &str, replacement: &str) -> String {
    replace_max(text, search, replacement, 1)
}

/// Replaces at most `max` occurrences of `search` with `replacement`.
///
/// # Examples
///
/// ```
/// use rust_string_utils::replace_max;
/// assert_eq!(replace_max("abaa", "a", "z", 2), "zbza");
/// assert_eq!(replace_max("abaa", "a", "z", 0), "abaa");
/// ```
pub fn replace_max(text: &str, search: &str, replacement: &str, max: usize) -> String {
    if search.is_empty() {
        return text.to_string();
    }
    text.replacen(search, replacement, max)
}

/// Replaces all occurrences of `search` with `replacement`, ignoring case.
///
/// # Examples
///
/// ```
/// use rust_string_utils::replace_ignore_case;
/// assert_eq!(replace_ignore_case("abA", "A", "z"), "zbz");
/// assert_eq!(replace_ignore_case("aba", "A", ""), "b");
/// ```
pub fn replace_ignore_case(text: &str, search: &str, replacement: &str) -> String {
    replace_max_ignore_case(text, search, replacement, usize::MAX)
}

/// Replaces the first occurrence of `search` with `replacement`, ignoring case.
///
/// # Examples
///
/// ```
/// use rust_string_utils::replace_once_ignore_case;
/// assert_eq!(replace_once_ignore_case("FoOFoofoo", "foo", ""), "Foofoo");
/// assert_eq!(replace_once_ignore_case("aba", "A", "z"), "zba");
/// ```
pub fn replace_once_ignore_case(text: &str, search: &str, replacement: &str) -> String {
    replace_max_ignore_case(text, search, replacement, 1)
}

/// Replaces at most `max` occurrences of `search` with `replacement`, ignoring case.
///
/// # Examples
///
/// ```
/// use rust_string_utils::replace_max_ignore_case;
/// assert_eq!(replace_max_ignore_case("abAa", "A", "z", 2), "zbza");
/// assert_eq!(replace_max_ignore_case("abAa", "A", "z", 0), "abAa");
/// ```
pub fn replace_max_ignore_case(text: &str, search: &str, replacement: &str, max: usize) -> String {
    if search.is_empty() {
        return text.to_string();
    }
    let mut result = String::with_capacity(text.len());
    let mut position = 0;
    for _ in 0..max {
        let Some((start, end)) = find_ignore_case(text, search, position) else {
            break;
        };
        result.push_str(&text[position..start]);
        result.push_str(replacement);
        position = end;
    }
    result.push_str(&text[position..]);
    result
}

/// Replaces all occurrences of each search string with its replacement, in a single pass.
///
/// Each pair is `(search, replacement)`. When several search strings match at the same
/// position the earliest pair wins. Pairs with an empty search string are ignored.
///
/// # Examples
///
/// ```
/// use rust_string_utils::replace_each;
/// assert_eq!(replace_each("abcde", &[("ab", "w"), ("d", "t")]), "wcte");
/// assert_eq!(replace_each("abcde", &[("ab", "d"), ("d", "t")]), "dcte");
/// ```
pub fn replace_each(text: &str, pairs: &[(&str, &str)]) -> String {
    let mut result = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((index, search, replacement)) = pairs
        .iter()
        .filter(|(search, _)| !search.is_empty())
        .filter_map(|(search, replacement)| {
            rest.find(search).map(|index| (index, search, replacement))
        })
        .min_by_key(|&(index, _, _)| index)
    {
        result.push_str(&rest[..index]);
        result.push_str(replacement);
        rest = &rest[index + search.len()..];
    }
    result.push_str(rest);
    result
}

/// Applies [`replace_each`] repeatedly until the string no longer changes.
///
/// Returns an error when the string still changes after `pairs.len() + 1` passes, which
/// happens when the output of one replacement is the input of another.
///
/// # Examples
///
/// ```
/// use rust_string_utils::replace_each_repeatedly;
/// assert_eq!(replace_each_repeatedly("abcde", &[("ab", "d"), ("d", "t")]).unwrap(), "tcte");
/// assert!(replace_each_repeatedly("abcde", &[("ab", "d"), ("d", "ab")]).is_err());
/// ```
pub fn replace_each_repeatedly(
    text: &str,
    pairs: &[(&str, &str)],
) -> Result<String, StringUtilsError> {
    let mut current = text.to_string();
    for _ in 0..pairs.len() + 2 {
        let next = replace_each(&current, pairs);
        if next == current {
            return Ok(current);
        }
        current = next;
    }
    Err(StringUtilsError::ReplacementCycle)
}

/// Replaces each character of `search_chars` with the character at the same position in
/// `replace_chars`. Characters without a counterpart are deleted.
///
/// # Examples
///
/// ```
/// use rust_string_utils::replace_chars_with;
/// assert_eq!(replace_chars_with("abcba", "bc", "yz"), "ayzya");
/// assert_eq!(replace_chars_with("abcba", "bc", "y"), "ayya");
/// ```
pub fn replace_chars_with(text: &str, search_chars: &str, replace_chars: &str) -> String {
    let replacements: Vec<char> = replace_chars.chars().collect();
    text.chars()
        .filter_map(
            |c| match search_chars.chars().position(|search| search == c) {
                Some(index) => replacements.get(index).copied(),
                None => Some(c),
            },
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_replace_once() {
        assert_eq!(replace_once("", "a", "z"), "");
        assert_eq!(replace_once("any", "", "z"), "any");
        assert_eq!(replace_once("aba", "a", ""), "ba");
        assert_eq!(replace_once("aba", "a", "z"), "zba");
        assert_eq!(replace_once("aba", "x", "z"), "aba");
    }

    #[test]
    fn test_replace_max() {
        assert_eq!(replace_max("", "a", "z", 2), "");
        assert_eq!(replace_max("any", "", "z", 2), "any");
        assert_eq!(replace_max("abaa", "a", "", 3), "b");
        assert_eq!(replace_max("abaa", "a", "z", 0), "abaa");
        assert_eq!(replace_max("abaa", "a", "z", 1), "zbaa");
        assert_eq!(replace_max("abaa", "a", "z", 2), "zbza");
        assert_eq!(replace_max("abaa", "a", "z", 9), "zbzz");
    }

    #[test]
    fn test_replace_ignore_case() {
        assert_eq!(replace_ignore_case("", "a", "z"), "");
        assert_eq!(replace_ignore_case("any", "", "z"), "any");
        assert_eq!(replace_ignore_case("aba", "a", ""), "b");
        assert_eq!(replace_ignore_case("abA", "A", "z"), "zbz");
        assert_eq!(replace_ignore_case("aba", "x", "z"), "aba");
        assert_eq!(replace_ignore_case("École éCOLE", "école", "x"), "x x");
    }

    #[test]
    fn test_replace_once_ignore_case() {
        assert_eq!(replace_once_ignore_case("", "a", "z"), "");
        assert_eq!(replace_once_ignore_case("any", "", "z"), "any");
        assert_eq!(replace_once_ignore_case("aba", "a", ""), "ba");
        assert_eq!(replace_once_ignore_case("aba", "A", "z"), "zba");
        assert_eq!(replace_once_ignore_case("FoOFoofoo", "foo", ""), "Foofoo");
        assert_eq!(replace_max_ignore_case("abAa", "A", "z", 0), "abAa");
        assert_eq!(replace_max_ignore_case("abAa", "A", "z", 2), "zbza");
    }

    #[test]
    fn test_replace_each() {
        assert_eq!(replace_each("", &[("a", "b")]), "");
        assert_eq!(replace_each("aba", &[]), "aba");
        assert_eq!(replace_each("aba", &[("", "z")]), "aba");
        assert_eq!(replace_each("aba", &[("a", "")]), "b");
        assert_eq!(replace_each("abcde", &[("ab", "w"), ("d", "t")]), "wcte");
        assert_eq!(replace_each("abcde", &[("ab", "d"), ("d", "t")]), "dcte");
        assert_eq!(replace_each("abcde", &[("a", "1"), ("ab", "2")]), "1bcde");
        assert_eq!(replace_each("abcde", &[("x", "1")]), "abcde");
    }

    #[test]
    fn test_replace_each_repeatedly() {
        assert_eq!(replace_each_repeatedly("", &[("a", "b")]).unwrap(), "");
        assert_eq!(replace_each_repeatedly("aba", &[]).unwrap(), "aba");
        assert_eq!(replace_each_repeatedly("aba", &[("a", "")]).unwrap(), "b");
        assert_eq!(
            replace_each_repeatedly("abcde", &[("ab", "w"), ("d", "t")]).unwrap(),
            "wcte"
        );
        assert_eq!(
            replace_each_repeatedly("abcde", &[("ab", "d"), ("d", "t")]).unwrap(),
            "tcte"
        );
        assert_eq!(
            replace_each_repeatedly("abcde", &[("a", "a")]).unwrap(),
            "abcde"
        );
        assert_eq!(
            replace_each_repeatedly("abcde", &[("ab", "d"), ("d", "ab")]),
            Err(StringUtilsError::ReplacementCycle)
        );
    }

    #[test]
    fn test_replace_chars_with() {
        assert_eq!(replace_chars_with("", "b", "y"), "");
        assert_eq!(replace_chars_with("abc", "", "y"), "abc");
        assert_eq!(replace_chars_with("abc", "b", ""), "ac");
        assert_eq!(replace_chars_with("abcba", "bc", "yz"), "ayzya");
        assert_eq!(replace_chars_with("abcba", "bc", "y"), "ayya");
        assert_eq!(replace_chars_with("abcba", "bc", "yzx"), "ayzya");
        assert_eq!(replace_chars_with("hello", "ho", "jy"), "jelly");
    }
}
