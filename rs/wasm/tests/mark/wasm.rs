use super::super::*;
use js_sys::Reflect;
use wasm_bindgen::JsValue;
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn exported_api_returns_serialized_matching_sentences() {
    let text = "First sentence. Rust is great! Last sentence.";
    let value = get_match_sentences("rust", text).unwrap();
    let result = value;
    let had_match = Reflect::get(&result, &JsValue::from_str(HAD_MATCH_PROPERTY))
        .unwrap()
        .as_bool()
        .unwrap();
    let index = Reflect::get(&result, &JsValue::from_str("index")).unwrap();
    let first = js_sys::Array::from(&index).get(0);

    assert!(had_match);
    assert_eq!(js_sys::Array::from(&index).length(), 1);
    let start = Reflect::get(&first, &JsValue::from_str("start"))
        .unwrap()
        .as_f64()
        .unwrap() as usize;
    let end = Reflect::get(&first, &JsValue::from_str("end"))
        .unwrap()
        .as_f64()
        .unwrap() as usize;
    assert_eq!(&text[start..end], "Rust is great! ");
}

#[wasm_bindgen_test]
fn exported_api_returns_empty_result_when_there_is_no_match() {
    let result = get_match_sentences("missing", "A sentence.").unwrap();

    assert!(
        !Reflect::get(&result, &JsValue::from_str(HAD_MATCH_PROPERTY))
            .unwrap()
            .as_bool()
            .unwrap()
    );
    assert_eq!(
        js_sys::Array::from(&Reflect::get(&result, &JsValue::from_str("index")).unwrap()).length(),
        0
    );
}

#[wasm_bindgen_test]
fn exported_api_rejects_empty_term_or_text() {
    let empty_text = get_match_sentences("rust", "").unwrap_err();
    assert!(empty_text.as_string().unwrap().contains("text must not be empty"));

    let empty_term = get_match_sentences("  ", "Rust").unwrap_err();
    assert!(empty_term.as_string().unwrap().contains("term must not be empty"));
}
