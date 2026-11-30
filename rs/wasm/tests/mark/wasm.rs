use super::super::*;
use serde_wasm_bindgen::from_value;
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn exported_api_returns_serialized_matching_sentences() {
    let text = "First sentence. Rust is great! Last sentence.";
    let value = get_match_sentences("rust", text).unwrap();
    let result: MatchResult = from_value(value).unwrap();

    assert!(result.had_match);
    assert_eq!(result.index.len(), 1);
    assert_eq!(result.index[0].matched, "Rust is great! ");
    assert_eq!(
        &text[result.index[0].start..result.index[0].end],
        result.index[0].matched
    );
}

#[wasm_bindgen_test]
fn exported_api_returns_empty_result_when_there_is_no_match() {
    let result: MatchResult = from_value(get_match_sentences("missing", "A sentence.").unwrap()).unwrap();

    assert!(!result.had_match);
    assert!(result.index.is_empty());
}

#[wasm_bindgen_test]
fn exported_api_rejects_empty_term_or_text() {
    let empty_text = get_match_sentences("rust", "").unwrap_err();
    assert!(empty_text.as_string().unwrap().contains("text must not be empty"));

    let empty_term = get_match_sentences("  ", "Rust").unwrap_err();
    assert!(empty_term.as_string().unwrap().contains("term must not be empty"));
}
