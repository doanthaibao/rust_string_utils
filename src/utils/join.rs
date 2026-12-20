/// Joins the elements of a slice into a single string, placing `separator` between them.
///
/// # Examples
///
/// ```
/// use rust_string_utils::join;
/// assert_eq!(join(&["a", "b", "c"], "--"), "a--b--c");
/// assert_eq!(join(&["a".to_string(), "b".to_string()], ""), "ab");
/// ```
pub fn join<T: AsRef<str>>(values: &[T], separator: &str) -> String {
    let mut result = String::new();
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            result.push_str(separator);
        }
        result.push_str(value.as_ref());
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_join() {
        assert_eq!(join::<&str>(&[], ","), "");
        assert_eq!(join(&["a"], ","), "a");
        assert_eq!(join(&["a", "b", "c"], "--"), "a--b--c");
        assert_eq!(join(&["a", "b", "c"], ""), "abc");
        assert_eq!(join(&["", "", "a"], ","), ",,a");
        assert_eq!(join(&["a".to_string(), "b".to_string()], ";"), "a;b");
    }
}
