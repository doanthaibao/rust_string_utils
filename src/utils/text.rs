pub(crate) fn char_index(text: &str, byte_index: usize) -> usize {
    text[..byte_index].chars().count()
}

pub(crate) fn byte_index(text: &str, char_index: usize) -> usize {
    text.char_indices()
        .nth(char_index)
        .map_or(text.len(), |(index, _)| index)
}

pub(crate) fn chars_eq_ignore_case(first: char, second: char) -> bool {
    first == second || first.to_lowercase().eq(second.to_lowercase())
}

pub(crate) fn prefix_len_ignore_case(text: &str, prefix: &str) -> Option<usize> {
    let mut text_chars = text.char_indices();
    for expected in prefix.chars() {
        let (_, actual) = text_chars.next()?;
        if !chars_eq_ignore_case(actual, expected) {
            return None;
        }
    }
    Some(text_chars.next().map_or(text.len(), |(index, _)| index))
}

pub(crate) fn suffix_start_ignore_case(text: &str, suffix: &str) -> Option<usize> {
    let mut text_chars = text.char_indices().rev();
    let mut start = text.len();
    for expected in suffix.chars().rev() {
        let (index, actual) = text_chars.next()?;
        if !chars_eq_ignore_case(actual, expected) {
            return None;
        }
        start = index;
    }
    Some(start)
}

fn boundaries(text: &str) -> impl DoubleEndedIterator<Item = usize> + '_ {
    text.char_indices()
        .map(|(index, _)| index)
        .chain(std::iter::once(text.len()))
}

pub(crate) fn find_ignore_case(text: &str, search: &str, from: usize) -> Option<(usize, usize)> {
    boundaries(text)
        .filter(|&index| index >= from)
        .find_map(|index| {
            prefix_len_ignore_case(&text[index..], search).map(|len| (index, index + len))
        })
}

pub(crate) fn rfind_ignore_case(text: &str, search: &str) -> Option<(usize, usize)> {
    boundaries(text).rev().find_map(|index| {
        prefix_len_ignore_case(&text[index..], search).map(|len| (index, index + len))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_char_and_byte_index() {
        assert_eq!(char_index("héllo", 3), 2);
        assert_eq!(byte_index("héllo", 2), 3);
        assert_eq!(byte_index("héllo", 9), 6);
    }

    #[test]
    fn test_prefix_len_ignore_case() {
        assert_eq!(prefix_len_ignore_case("ÉCOLE", "éc"), Some(3));
        assert_eq!(prefix_len_ignore_case("abc", "ABC"), Some(3));
        assert_eq!(prefix_len_ignore_case("abc", "abd"), None);
        assert_eq!(prefix_len_ignore_case("ab", "abc"), None);
        assert_eq!(prefix_len_ignore_case("ab", ""), Some(0));
    }

    #[test]
    fn test_suffix_start_ignore_case() {
        assert_eq!(suffix_start_ignore_case("abcDEF", "def"), Some(3));
        assert_eq!(suffix_start_ignore_case("abc", "xbc"), None);
        assert_eq!(suffix_start_ignore_case("bc", "abc"), None);
        assert_eq!(suffix_start_ignore_case("abc", ""), Some(3));
    }

    #[test]
    fn test_find_ignore_case() {
        assert_eq!(find_ignore_case("aBcabc", "BC", 0), Some((1, 3)));
        assert_eq!(find_ignore_case("aBcabc", "BC", 2), Some((4, 6)));
        assert_eq!(find_ignore_case("abc", "", 3), Some((3, 3)));
        assert_eq!(find_ignore_case("abc", "x", 0), None);
        assert_eq!(rfind_ignore_case("aBcabc", "BC"), Some((4, 6)));
        assert_eq!(rfind_ignore_case("abc", ""), Some((3, 3)));
        assert_eq!(rfind_ignore_case("abc", "x"), None);
    }
}
