#[derive(Clone, Copy, PartialEq)]
enum CharType {
    Upper,
    Lower,
    Letter,
    Digit,
    Whitespace,
    Other,
}

fn char_type(c: char) -> CharType {
    if c.is_uppercase() {
        CharType::Upper
    } else if c.is_lowercase() {
        CharType::Lower
    } else if c.is_alphabetic() {
        CharType::Letter
    } else if c.is_numeric() {
        CharType::Digit
    } else if c.is_whitespace() {
        CharType::Whitespace
    } else {
        CharType::Other
    }
}

fn is_separator(separator_chars: &str) -> impl Fn(char) -> bool + '_ {
    move |c| {
        if separator_chars.is_empty() {
            c.is_whitespace()
        } else {
            separator_chars.contains(c)
        }
    }
}

fn non_empty_tokens<'a>(tokens: impl Iterator<Item = &'a str>) -> Vec<String> {
    tokens
        .filter(|token| !token.is_empty())
        .map(str::to_string)
        .collect()
}

/// Splits a string on any character of `separator_chars`, treating adjacent separators as one.
/// An empty `separator_chars` splits on whitespace.
///
/// # Examples
///
/// ```
/// use rust_string_utils::split_by_chars;
/// assert_eq!(split_by_chars("ab:cd.ef", ":."), vec!["ab", "cd", "ef"]);
/// assert_eq!(split_by_chars("a::b", ":"), vec!["a", "b"]);
/// ```
pub fn split_by_chars(text: &str, separator_chars: &str) -> Vec<String> {
    non_empty_tokens(text.split(is_separator(separator_chars)))
}

/// Splits a string on any character of `separator_chars`, keeping the empty tokens between
/// adjacent separators. An empty `separator_chars` splits on whitespace.
///
/// # Examples
///
/// ```
/// use rust_string_utils::split_preserve_all_tokens;
/// assert_eq!(split_preserve_all_tokens("a::b:", ":"), vec!["a", "", "b", ""]);
/// assert!(split_preserve_all_tokens("", ":").is_empty());
/// ```
pub fn split_preserve_all_tokens(text: &str, separator_chars: &str) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }
    text.split(is_separator(separator_chars))
        .map(str::to_string)
        .collect()
}

/// Splits a string on the whole `separator` string, treating adjacent separators as one.
/// An empty `separator` splits on whitespace.
///
/// # Examples
///
/// ```
/// use rust_string_utils::split_by_whole_separator;
/// assert_eq!(split_by_whole_separator("ab-!-cd-!-ef", "-!-"), vec!["ab", "cd", "ef"]);
/// assert_eq!(split_by_whole_separator("ab de", ""), vec!["ab", "de"]);
/// ```
pub fn split_by_whole_separator(text: &str, separator: &str) -> Vec<String> {
    if separator.is_empty() {
        return split_by_chars(text, separator);
    }
    non_empty_tokens(text.split(separator))
}

/// Splits a string on the whole `separator` string, keeping the empty tokens between
/// adjacent separators. An empty `separator` splits on whitespace.
///
/// # Examples
///
/// ```
/// use rust_string_utils::split_by_whole_separator_preserve_all_tokens;
/// assert_eq!(
///     split_by_whole_separator_preserve_all_tokens("ab::::cd", "::"),
///     vec!["ab", "", "cd"]
/// );
/// ```
pub fn split_by_whole_separator_preserve_all_tokens(text: &str, separator: &str) -> Vec<String> {
    if separator.is_empty() || text.is_empty() {
        return split_preserve_all_tokens(text, separator);
    }
    text.split(separator).map(str::to_string).collect()
}

/// Splits a string into runs of characters of the same type: upper case letters, lower case
/// letters, other letters, numeric characters, whitespace and everything else.
///
/// # Examples
///
/// ```
/// use rust_string_utils::split_by_character_type;
/// assert_eq!(split_by_character_type("foo200Bar"), vec!["foo", "200", "B", "ar"]);
/// assert_eq!(split_by_character_type("ab de"), vec!["ab", " ", "de"]);
/// ```
pub fn split_by_character_type(text: &str) -> Vec<String> {
    split_by_type(text, false)
}

/// Splits a string like [`split_by_character_type`], except that an upper case letter
/// followed by lower case letters starts a new token together with them.
///
/// # Examples
///
/// ```
/// use rust_string_utils::split_by_character_type_camel_case;
/// assert_eq!(split_by_character_type_camel_case("foo200Bar"), vec!["foo", "200", "Bar"]);
/// assert_eq!(split_by_character_type_camel_case("ASFRules"), vec!["ASF", "Rules"]);
/// ```
pub fn split_by_character_type_camel_case(text: &str) -> Vec<String> {
    split_by_type(text, true)
}

fn split_by_type(text: &str, camel_case: bool) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut token_start = 0;
    let mut previous: Option<(usize, CharType)> = None;
    for (position, c) in text.char_indices() {
        let current = char_type(c);
        if let Some((previous_position, previous_type)) = previous {
            if current != previous_type {
                let split_at =
                    if camel_case && current == CharType::Lower && previous_type == CharType::Upper
                    {
                        previous_position
                    } else {
                        position
                    };
                if split_at != token_start {
                    tokens.push(text[token_start..split_at].to_string());
                    token_start = split_at;
                }
            }
        }
        previous = Some((position, current));
    }
    if !text.is_empty() {
        tokens.push(text[token_start..].to_string());
    }
    tokens
}

/// Reverses the order of the tokens of a string that are delimited by `separator`.
///
/// # Examples
///
/// ```
/// use rust_string_utils::reverse_delimited;
/// assert_eq!(reverse_delimited("a.b.c", '.'), "c.b.a");
/// assert_eq!(reverse_delimited("a.b.c", 'x'), "a.b.c");
/// ```
pub fn reverse_delimited(text: &str, separator: char) -> String {
    let mut tokens: Vec<&str> = text
        .split(separator)
        .filter(|token| !token.is_empty())
        .collect();
    tokens.reverse();
    tokens.join(separator.encode_utf8(&mut [0; 4]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_by_chars() {
        assert!(split_by_chars("", ".").is_empty());
        assert_eq!(split_by_chars("abc def", ""), vec!["abc", "def"]);
        assert_eq!(split_by_chars("abc  def", " "), vec!["abc", "def"]);
        assert_eq!(split_by_chars("ab:cd:ef", ":"), vec!["ab", "cd", "ef"]);
        assert_eq!(split_by_chars("a.b:c", ".:"), vec!["a", "b", "c"]);
        assert_eq!(split_by_chars("a..b.c", "."), vec!["a", "b", "c"]);
    }

    #[test]
    fn test_split_preserve_all_tokens() {
        assert!(split_preserve_all_tokens("", ":").is_empty());
        assert_eq!(split_preserve_all_tokens("abc def", ""), vec!["abc", "def"]);
        assert_eq!(
            split_preserve_all_tokens("ab   de fg", ""),
            vec!["ab", "", "", "de", "fg"]
        );
        assert_eq!(
            split_preserve_all_tokens("ab:cd:ef", ":"),
            vec!["ab", "cd", "ef"]
        );
        assert_eq!(
            split_preserve_all_tokens("ab:cd:ef:", ":"),
            vec!["ab", "cd", "ef", ""]
        );
        assert_eq!(
            split_preserve_all_tokens(":cd:ef", ":"),
            vec!["", "cd", "ef"]
        );
        assert_eq!(
            split_preserve_all_tokens("ab::cd:ef", ":"),
            vec!["ab", "", "cd", "ef"]
        );
    }

    #[test]
    fn test_split_by_whole_separator() {
        assert!(split_by_whole_separator("", ":").is_empty());
        assert_eq!(
            split_by_whole_separator("ab de fg", ""),
            vec!["ab", "de", "fg"]
        );
        assert_eq!(
            split_by_whole_separator("ab   de fg", ""),
            vec!["ab", "de", "fg"]
        );
        assert_eq!(
            split_by_whole_separator("ab:cd:ef", ":"),
            vec!["ab", "cd", "ef"]
        );
        assert_eq!(
            split_by_whole_separator("ab-!-cd-!-ef", "-!-"),
            vec!["ab", "cd", "ef"]
        );
        assert_eq!(
            split_by_whole_separator("ab-!--!-cd", "-!-"),
            vec!["ab", "cd"]
        );
    }

    #[test]
    fn test_split_by_whole_separator_preserve_all_tokens() {
        assert!(split_by_whole_separator_preserve_all_tokens("", ":").is_empty());
        assert_eq!(
            split_by_whole_separator_preserve_all_tokens("ab   de fg", ""),
            vec!["ab", "", "", "de", "fg"]
        );
        assert_eq!(
            split_by_whole_separator_preserve_all_tokens("ab:cd:ef", ":"),
            vec!["ab", "cd", "ef"]
        );
        assert_eq!(
            split_by_whole_separator_preserve_all_tokens("ab-!-cd-!-ef", "-!-"),
            vec!["ab", "cd", "ef"]
        );
        assert_eq!(
            split_by_whole_separator_preserve_all_tokens("ab-!--!-cd", "-!-"),
            vec!["ab", "", "cd"]
        );
    }

    #[test]
    fn test_split_by_character_type() {
        assert!(split_by_character_type("").is_empty());
        assert_eq!(
            split_by_character_type("ab de fg"),
            vec!["ab", " ", "de", " ", "fg"]
        );
        assert_eq!(
            split_by_character_type("ab   de fg"),
            vec!["ab", "   ", "de", " ", "fg"]
        );
        assert_eq!(
            split_by_character_type("ab:cd:ef"),
            vec!["ab", ":", "cd", ":", "ef"]
        );
        assert_eq!(split_by_character_type("number5"), vec!["number", "5"]);
        assert_eq!(split_by_character_type("fooBar"), vec!["foo", "B", "ar"]);
        assert_eq!(
            split_by_character_type("foo200Bar"),
            vec!["foo", "200", "B", "ar"]
        );
        assert_eq!(split_by_character_type("ASFRules"), vec!["ASFR", "ules"]);
        assert_eq!(split_by_character_type("ab中文"), vec!["ab", "中文"]);
    }

    #[test]
    fn test_split_by_character_type_camel_case() {
        assert!(split_by_character_type_camel_case("").is_empty());
        assert_eq!(
            split_by_character_type_camel_case("ab de fg"),
            vec!["ab", " ", "de", " ", "fg"]
        );
        assert_eq!(
            split_by_character_type_camel_case("ab:cd:ef"),
            vec!["ab", ":", "cd", ":", "ef"]
        );
        assert_eq!(
            split_by_character_type_camel_case("number5"),
            vec!["number", "5"]
        );
        assert_eq!(
            split_by_character_type_camel_case("fooBar"),
            vec!["foo", "Bar"]
        );
        assert_eq!(
            split_by_character_type_camel_case("foo200Bar"),
            vec!["foo", "200", "Bar"]
        );
        assert_eq!(
            split_by_character_type_camel_case("ASFRules"),
            vec!["ASF", "Rules"]
        );
        assert_eq!(split_by_character_type_camel_case("Bar"), vec!["Bar"]);
    }

    #[test]
    fn test_reverse_delimited() {
        assert_eq!(reverse_delimited("", '.'), "");
        assert_eq!(reverse_delimited("a.b.c", 'x'), "a.b.c");
        assert_eq!(reverse_delimited("a.b.c", '.'), "c.b.a");
        assert_eq!(reverse_delimited("a..b", '.'), "b.a");
    }
}
