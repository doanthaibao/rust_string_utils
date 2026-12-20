
# Rust String Utilities

## Status

[![Rust](https://github.com/doanthaibao/rust_string_utils/actions/workflows/rust.yml/badge.svg)](https://github.com/doanthaibao/rust_string_utils/actions/workflows/rust.yml)
[![codecov](https://codecov.io/gh/doanthaibao/rust_string_utils/graph/badge.svg?token=W6QKS309FV)](https://codecov.io/gh/doanthaibao/rust_string_utils)
[![crate.io downloads](https://img.shields.io/crates/d/rust_string_utils)](https://crates.io/crates/rust_string_utils)
[![crate.io version](https://img.shields.io/crates/v/rust_string_utils)](https://crates.io/crates/rust_string_utils)
[![docs](https://docs.rs/rust_string_utils/badge.svg)](https://docs.rs/rust_string_utils)

## Description
`rust_string_utils` is a Rust library providing various utility functions for string manipulation.

## Repository
[GitHub Repository](https://github.com/doanthaibao/rust_string_utils)

## Crates.io
[Rust_String_Utils](https://crates.io/crates/rust_string_utils)

## Documentation
[Documentation](https://docs.rs/rust_string_utils/latest/rust_string_utils)

## Installation

Add the following to your `Cargo.toml`:

```toml
[dependencies]
rust_string_utils = "0.1.21"
```

## List of methods

```rust
rust_string_utils::byte_array_to_string;
rust_string_utils::compare;
rust_string_utils::compare_ignore_case;
rust_string_utils::count_matches;
rust_string_utils::equals;
rust_string_utils::index_of;
rust_string_utils::index_of_from;
rust_string_utils::last_index_of;
rust_string_utils::is_blank;
rust_string_utils::is_empty;
rust_string_utils::join_char;
rust_string_utils::overlay;
rust_string_utils::replace;
rust_string_utils::replace_chars;
rust_string_utils::reverse;
rust_string_utils::rotate;
rust_string_utils::split;
rust_string_utils::split_with_separator;
rust_string_utils::end_with;
rust_string_utils::start_with;
rust_string_utils::swap_case;
rust_string_utils::timestamp_to_string;
rust_string_utils::trip;
rust_string_utils::remove;
rust_string_utils::delete_white_space;
rust_string_utils::remove_ignore_case;
rust_string_utils::find_range_between_delimiters;
rust_string_utils::get_text_including_delimiters;
rust_string_utils::find_range_between_delimiters;
rust_string_utils::count_string_bytes;
rust_string_utils::slice_string_between;
rust_string_utils::chop;
rust_string_utils::chomp;
rust_string_utils::append_if_missing_ignore_case;
rust_string_utils::append_if_missing;
rust_string_utils::prepend_if_missing_ignore_case;
rust_string_utils::prepend_if_missing;
rust_string_utils::is_alpha;
rust_string_utils::is_alphanumeric;
rust_string_utils::is_alphanumeric_space;
rust_string_utils::is_alpha_space;
rust_string_utils::is_ascii_printable;
rust_string_utils::equals_ignore_case;
rust_string_utils::count_matches_str;
rust_string_utils::abbreviate;
rust_string_utils::abbreviate_with_offset;
rust_string_utils::abbreviate_with_marker;
rust_string_utils::abbreviate_with_marker_and_offset;
rust_string_utils::abbreviate_middle;
rust_string_utils::truncate;
rust_string_utils::truncate_from;
rust_string_utils::starts_with_ignore_case;
rust_string_utils::ends_with_ignore_case;
rust_string_utils::starts_with_any;
rust_string_utils::ends_with_any;
rust_string_utils::equals_any;
rust_string_utils::equals_any_ignore_case;
rust_string_utils::capitalize;
rust_string_utils::uncapitalize;
rust_string_utils::is_all_lower_case;
rust_string_utils::is_all_upper_case;
rust_string_utils::is_mixed_case;
rust_string_utils::is_numeric;
rust_string_utils::is_numeric_space;
rust_string_utils::is_whitespace;
rust_string_utils::is_not_empty;
rust_string_utils::is_not_blank;
rust_string_utils::is_any_empty;
rust_string_utils::is_none_empty;
rust_string_utils::is_all_empty;
rust_string_utils::is_any_blank;
rust_string_utils::is_none_blank;
rust_string_utils::is_all_blank;
rust_string_utils::contains;
rust_string_utils::contains_ignore_case;
rust_string_utils::contains_any;
rust_string_utils::contains_any_ignore_case;
rust_string_utils::contains_any_char;
rust_string_utils::contains_none;
rust_string_utils::contains_only;
rust_string_utils::contains_whitespace;
rust_string_utils::default_string;
rust_string_utils::default_if_empty;
rust_string_utils::default_if_blank;
rust_string_utils::get_if_empty;
rust_string_utils::get_if_blank;
rust_string_utils::first_non_empty;
rust_string_utils::first_non_blank;
rust_string_utils::index_of_difference;
rust_string_utils::difference;
rust_string_utils::get_common_prefix;
rust_string_utils::get_digits;
rust_string_utils::levenshtein_distance;
rust_string_utils::levenshtein_distance_with_threshold;
rust_string_utils::jaro_winkler_distance;
rust_string_utils::StringUtilsError;
rust_string_utils::index_of_any;
rust_string_utils::last_index_of_any;
rust_string_utils::index_of_any_char;
rust_string_utils::index_of_any_but;
rust_string_utils::index_of_ignore_case;
rust_string_utils::index_of_ignore_case_from;
rust_string_utils::last_index_of_ignore_case;
rust_string_utils::ordinal_index_of;
rust_string_utils::last_ordinal_index_of;
rust_string_utils::join;
rust_string_utils::left_pad;
rust_string_utils::right_pad;
rust_string_utils::center;
rust_string_utils::repeat;
rust_string_utils::repeat_with_separator;
rust_string_utils::remove_start;
rust_string_utils::remove_end;
rust_string_utils::remove_start_ignore_case;
rust_string_utils::remove_end_ignore_case;
rust_string_utils::remove_char;
rust_string_utils::replace_once;
rust_string_utils::replace_max;
rust_string_utils::replace_ignore_case;
rust_string_utils::replace_once_ignore_case;
rust_string_utils::replace_max_ignore_case;
rust_string_utils::replace_each;
rust_string_utils::replace_each_repeatedly;
rust_string_utils::replace_chars_with;
rust_string_utils::split_by_chars;
rust_string_utils::split_preserve_all_tokens;
rust_string_utils::split_by_whole_separator;
rust_string_utils::split_by_whole_separator_preserve_all_tokens;
rust_string_utils::split_by_character_type;
rust_string_utils::split_by_character_type_camel_case;
rust_string_utils::reverse_delimited;
rust_string_utils::strip;
rust_string_utils::strip_start;
rust_string_utils::strip_end;
rust_string_utils::strip_chars;
rust_string_utils::strip_start_chars;
rust_string_utils::strip_end_chars;
rust_string_utils::strip_all;
rust_string_utils::strip_to_none;
rust_string_utils::trim;
rust_string_utils::trim_to_none;
rust_string_utils::normalize_space;
rust_string_utils::substring;
rust_string_utils::substring_from;
rust_string_utils::left;
rust_string_utils::right;
rust_string_utils::mid;
rust_string_utils::substring_before;
rust_string_utils::substring_after;
rust_string_utils::substring_before_last;
rust_string_utils::substring_after_last;
rust_string_utils::substring_between;
rust_string_utils::substrings_between;
rust_string_utils::wrap;
rust_string_utils::wrap_if_missing;
rust_string_utils::unwrap;

```

## License

This project is licensed under either of

- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)


