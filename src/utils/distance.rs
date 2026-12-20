/// Returns the Levenshtein distance between two strings: the number of single character
/// insertions, deletions or substitutions needed to change one into the other.
///
/// # Examples
///
/// ```
/// use rust_string_utils::levenshtein_distance;
/// assert_eq!(levenshtein_distance("elephant", "hippo"), 7);
/// assert_eq!(levenshtein_distance("frog", "fog"), 1);
/// ```
pub fn levenshtein_distance(first: &str, second: &str) -> usize {
    let second_chars: Vec<char> = second.chars().collect();
    let mut costs: Vec<usize> = (0..=second_chars.len()).collect();
    for (row, first_char) in first.chars().enumerate() {
        let mut diagonal = costs[0];
        costs[0] = row + 1;
        for (column, second_char) in second_chars.iter().enumerate() {
            let substitution = diagonal + usize::from(first_char != *second_char);
            diagonal = costs[column + 1];
            costs[column + 1] = substitution.min(diagonal + 1).min(costs[column] + 1);
        }
    }
    costs[second_chars.len()]
}

/// Returns the Levenshtein distance between two strings, or `None` when it exceeds `threshold`.
///
/// # Examples
///
/// ```
/// use rust_string_utils::levenshtein_distance_with_threshold;
/// assert_eq!(levenshtein_distance_with_threshold("elephant", "hippo", 7), Some(7));
/// assert_eq!(levenshtein_distance_with_threshold("elephant", "hippo", 6), None);
/// ```
pub fn levenshtein_distance_with_threshold(
    first: &str,
    second: &str,
    threshold: usize,
) -> Option<usize> {
    Some(levenshtein_distance(first, second)).filter(|&distance| distance <= threshold)
}

/// Returns the Jaro-Winkler similarity of two strings, rounded to two decimal places.
///
/// The result ranges from `0.0` (nothing in common) to `1.0` (identical).
///
/// # Examples
///
/// ```
/// use rust_string_utils::jaro_winkler_distance;
/// assert_eq!(jaro_winkler_distance("frog", "fog"), 0.93);
/// assert_eq!(jaro_winkler_distance("fly", "ant"), 0.0);
/// ```
pub fn jaro_winkler_distance(first: &str, second: &str) -> f64 {
    let first: Vec<char> = first.chars().collect();
    let second: Vec<char> = second.chars().collect();
    let (longer, shorter) = if first.len() > second.len() {
        (&first, &second)
    } else {
        (&second, &first)
    };
    let range = (longer.len() / 2).saturating_sub(1);
    let mut shorter_matched = vec![false; shorter.len()];
    let mut longer_matched = vec![false; longer.len()];
    for (index, c) in shorter.iter().enumerate() {
        let window = index.saturating_sub(range)..(index + range + 1).min(longer.len());
        if let Some(found) = window
            .into_iter()
            .find(|&candidate| !longer_matched[candidate] && longer[candidate] == *c)
        {
            shorter_matched[index] = true;
            longer_matched[found] = true;
        }
    }
    let shorter_matches = matched_chars(shorter, &shorter_matched);
    let longer_matches = matched_chars(longer, &longer_matched);
    if shorter_matches.is_empty() {
        return 0.0;
    }
    let matches = shorter_matches.len() as f64;
    let transpositions = shorter_matches
        .iter()
        .zip(&longer_matches)
        .filter(|(a, b)| a != b)
        .count()
        / 2;
    let prefix = first
        .iter()
        .zip(&second)
        .take_while(|(a, b)| a == b)
        .count();
    let jaro = (matches / first.len() as f64
        + matches / second.len() as f64
        + (matches - transpositions as f64) / matches)
        / 3.0;
    let similarity = if jaro < 0.7 {
        jaro
    } else {
        jaro + f64::min(0.1, 1.0 / longer.len() as f64) * prefix as f64 * (1.0 - jaro)
    };
    (similarity * 100.0).round() / 100.0
}

fn matched_chars(chars: &[char], matched: &[bool]) -> Vec<char> {
    chars
        .iter()
        .zip(matched)
        .filter(|(_, &is_matched)| is_matched)
        .map(|(&c, _)| c)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_levenshtein_distance() {
        assert_eq!(levenshtein_distance("", ""), 0);
        assert_eq!(levenshtein_distance("", "a"), 1);
        assert_eq!(levenshtein_distance("aaapppp", ""), 7);
        assert_eq!(levenshtein_distance("frog", "fog"), 1);
        assert_eq!(levenshtein_distance("fly", "ant"), 3);
        assert_eq!(levenshtein_distance("elephant", "hippo"), 7);
        assert_eq!(levenshtein_distance("hippo", "elephant"), 7);
        assert_eq!(levenshtein_distance("hippo", "zzzzzzzz"), 8);
        assert_eq!(levenshtein_distance("hello", "hallo"), 1);
        assert_eq!(levenshtein_distance("héllo", "hello"), 1);
    }

    #[test]
    fn test_levenshtein_distance_with_threshold() {
        assert_eq!(levenshtein_distance_with_threshold("", "", 0), Some(0));
        assert_eq!(
            levenshtein_distance_with_threshold("aaapppp", "", 8),
            Some(7)
        );
        assert_eq!(
            levenshtein_distance_with_threshold("aaapppp", "", 7),
            Some(7)
        );
        assert_eq!(levenshtein_distance_with_threshold("aaapppp", "", 6), None);
        assert_eq!(
            levenshtein_distance_with_threshold("elephant", "hippo", 7),
            Some(7)
        );
        assert_eq!(
            levenshtein_distance_with_threshold("elephant", "hippo", 6),
            None
        );
    }

    #[test]
    fn test_jaro_winkler_distance() {
        assert_eq!(jaro_winkler_distance("", ""), 0.0);
        assert_eq!(jaro_winkler_distance("", "a"), 0.0);
        assert_eq!(jaro_winkler_distance("aaapppp", ""), 0.0);
        assert_eq!(jaro_winkler_distance("frog", "fog"), 0.93);
        assert_eq!(jaro_winkler_distance("fly", "ant"), 0.0);
        assert_eq!(jaro_winkler_distance("elephant", "hippo"), 0.44);
        assert_eq!(jaro_winkler_distance("hippo", "elephant"), 0.44);
        assert_eq!(jaro_winkler_distance("hippo", "zzzzzzzz"), 0.0);
        assert_eq!(jaro_winkler_distance("hello", "hallo"), 0.88);
        assert_eq!(jaro_winkler_distance("ABC Corporation", "ABC Corp"), 0.93);
        assert_eq!(
            jaro_winkler_distance("D N H Enterprises Inc", "D & H Enterprises, Inc."),
            0.95
        );
        assert_eq!(
            jaro_winkler_distance(
                "My Gym Children's Fitness Center",
                "My Gym. Childrens Fitness"
            ),
            0.92
        );
        assert_eq!(jaro_winkler_distance("PENNSYLVANIA", "PENNCISYLVNIA"), 0.88);
        assert_eq!(jaro_winkler_distance("abc", "abc"), 1.0);
    }
}
