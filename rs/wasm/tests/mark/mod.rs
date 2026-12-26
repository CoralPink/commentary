use super::*;

fn ranges(term: &str, text: &str) -> Vec<Utf16Range> {
    let terms = term.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>();
    get_range(&terms, text, &create_index_map(text))
}

#[test]
fn test_get_match_range_basic() {
    let text = "Hello Rust World!";
    let result = ranges("Rust", text);

    assert_eq!(result.len(), 1);
    assert_eq!(result[0].matched, "Rust");
    assert_eq!(&text[result[0].start..result[0].end], result[0].matched);
}

#[test]
fn test_case_insensitive_matching() {
    let result = ranges("rust", "Rust rust RUST");
    let matched: Vec<_> = result.iter().map(|range| range.matched.as_str()).collect();
    assert_eq!(matched, vec!["Rust", "rust", "RUST"]);
}

#[test]
fn test_unicode_accented_characters() {
    let result = ranges("café", "Café au lait");
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].matched, "Café");
    assert_eq!((result[0].start, result[0].end), (0, 4));
}

#[test]
fn test_unicode_emoji_surrogate_pairs() {
    let result = ranges("😊", "😊😊");
    assert_eq!(result.len(), 2);
    assert_eq!((result[0].start, result[0].end), (0, 2));
    assert_eq!((result[1].start, result[1].end), (2, 4));
}

#[test]
fn test_multiple_search_terms() {
    let result = ranges("foo baz", "foo bar baz foo");
    let mut matched: Vec<_> = result.iter().map(|range| range.matched.as_str()).collect();
    matched.sort_unstable();
    assert_eq!(matched, vec!["baz", "foo", "foo"]);
}

#[test]
fn test_overlapping_matches_are_non_overlapping() {
    let result = ranges("aba", "ababa");
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].matched, "aba");
    assert_eq!((result[0].start, result[0].end), (0, 3));
}

#[test]
fn test_sentence_matching_returns_whole_matching_sentences() {
    let text = "First sentence. Rust is great! Last sentence.";
    let terms = vec!["rust".to_string()];
    let result = get_sentences(&terms, text);

    assert_eq!(result.len(), 1);
    assert_eq!(&text[result[0].start..result[0].end], "Rust is great! ");
}

#[test]
fn sentence_matching_uses_later_terms_and_preserves_utf16_offsets() {
    let text = "😊. CAFÉ! End.";
    let terms = vec!["missing".to_string(), "café".to_string()];
    let result = get_sentences(&terms, text);

    assert_eq!(result.len(), 1);
    assert_eq!(result[0].matched, "CAFÉ! ");
    assert_eq!((result[0].start, result[0].end), (4, 10));
}

#[test]
fn merges_adjacent_sentences_but_preserves_gaps_in_utf16_offsets() {
    let result = get_sentences(&["rust".to_string()], "Rust! 😊 Rust! Skip! Rust!");

    assert_eq!(result.len(), 2);
    assert_eq!((result[0].start, result[0].end), (0, 15));
    assert_eq!((result[1].start, result[1].end), (21, 26));
}

#[cfg(target_arch = "wasm32")]
#[path = "wasm.rs"]
mod wasm;
