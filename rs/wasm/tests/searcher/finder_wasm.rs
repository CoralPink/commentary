use super::super::*;
use js_sys::{Object, Reflect};
use wasm_bindgen::JsValue;
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

fn make_doc_map(id: &str, body: &str, breadcrumbs: &str) -> Object {
    let doc = Object::new();
    Reflect::set(&doc, &JsValue::from_str("id"), &JsValue::from_str(id)).unwrap();
    Reflect::set(&doc, &JsValue::from_str("body"), &JsValue::from_str(body)).unwrap();
    Reflect::set(&doc, &JsValue::from_str("breadcrumbs"), &JsValue::from_str(breadcrumbs)).unwrap();

    let docs = Object::new();
    Reflect::set(&docs, &JsValue::from_str(id), doc.as_ref()).unwrap();
    docs
}

fn unpack(result: Box<[u8]>) -> (String, String) {
    let header_len = u32::from_le_bytes(result[0..4].try_into().unwrap()) as usize;
    let html_len = u32::from_le_bytes(result[4..8].try_into().unwrap()) as usize;
    let header_start = 8;
    let html_start = header_start + header_len;
    let html_end = html_start + html_len;

    (
        String::from_utf8(result[header_start..html_start].to_vec()).unwrap(),
        String::from_utf8(result[html_start..html_end].to_vec()).unwrap(),
    )
}

fn make_finder() -> Finder {
    let doc_urls = js_sys::Array::new();
    doc_urls.push(&JsValue::from_str("guide.html#intro"));
    let docs = make_doc_map("0", "rust & <unsafe>", "Manual <Root>");
    Finder::new("/root/", doc_urls.into(), docs.into()).unwrap()
}

#[wasm_bindgen_test]
fn constructor_rejects_invalid_url_tables_and_document_maps() {
    let invalid_urls = Finder::new("/", JsValue::from_str("not an array"), Object::new().into())
        .err()
        .unwrap();
    assert!(invalid_urls.as_string().unwrap().contains("Failed to convert doc_urls"));

    let invalid_docs = Finder::new("/", js_sys::Array::new().into(), JsValue::NULL)
        .err()
        .unwrap();
    assert!(
        invalid_docs
            .as_string()
            .unwrap()
            .contains("Failed to convert to Object")
    );
}

#[wasm_bindgen_test]
fn short_queries_return_the_initial_prompt_and_empty_html() {
    let finder = make_finder();

    for query in ["", "a", " "] {
        let (header, html) = unpack(finder.search(query));
        assert_eq!(header, MESSAGE_INITIAL);
        assert!(html.is_empty());
    }
}

#[wasm_bindgen_test]
fn one_full_width_character_is_a_search_query() {
    let docs = Object::new();
    let finder = Finder::new("/", js_sys::Array::new().into(), docs.into()).unwrap();

    let (header, html) = unpack(finder.search("猫"));
    assert_eq!(header, "0 search results for : 猫");
    assert!(html.is_empty());
}

#[wasm_bindgen_test]
fn search_returns_result_count_escaped_html_and_encoded_link() {
    let finder = make_finder();
    let (header, html) = unpack(finder.search(" RUST "));

    assert_eq!(header, "1 search results for : RUST");
    assert!(html.contains("data-href=\"/root/guide.html?mark=rust#intro\""));
    assert!(html.contains("data-label=\"Manual &lt;Root&gt;\""));
    assert!(html.contains("<mark>rust</mark> &amp; &lt;unsafe"));
}

#[wasm_bindgen_test]
fn search_requires_contiguous_terms_but_ignores_order_between_terms() {
    let docs = Object::new();
    for (id, body) in [("0", "太陽が昇る"), ("1", "郎の後に太がある"), ("2", "太郎がいる")] {
        let doc = Object::new();
        Reflect::set(&doc, &JsValue::from_str("id"), &JsValue::from_str(id)).unwrap();
        Reflect::set(&doc, &JsValue::from_str("body"), &JsValue::from_str(body)).unwrap();
        Reflect::set(&doc, &JsValue::from_str("breadcrumbs"), &JsValue::from_str("Guide")).unwrap();
        Reflect::set(&docs, &JsValue::from_str(id), doc.as_ref()).unwrap();
    }

    let urls = js_sys::Array::new();
    for url in ["solar.html", "reverse.html", "exact.html"] {
        urls.push(&JsValue::from_str(url));
    }
    let finder = Finder::new("/root/", urls.into(), docs.into()).unwrap();

    let (contiguous_header, contiguous_html) = unpack(finder.search("太郎"));
    assert_eq!(contiguous_header, "1 search results for : 太郎");
    assert!(contiguous_html.contains("exact.html"));
    assert!(!contiguous_html.contains("solar.html"));

    let (separated_header, separated_html) = unpack(finder.search("太 郎"));
    assert_eq!(separated_header, "2 search results for : 太 郎");
    assert!(separated_html.contains("reverse.html"));
    assert!(separated_html.contains("exact.html"));
    assert!(!separated_html.contains("solar.html"));
}

#[wasm_bindgen_test]
fn subsequent_searches_clear_previous_result_html() {
    let finder = make_finder();
    let (_, first_html) = unpack(finder.search("rust"));
    let (header, second_html) = unpack(finder.search("zzzz"));

    assert!(first_html.contains("<mark>rust</mark>"));
    assert_eq!(header, "0 search results for : zzzz");
    assert!(second_html.is_empty());
}

#[wasm_bindgen_test]
fn only_the_first_eight_terms_are_used_for_marking() {
    let body = "rust alpha bravo charlie delta echo foxtrot golf hotel";
    let docs = make_doc_map("0", body, "Guide");
    let urls = js_sys::Array::new();
    urls.push(&JsValue::from_str("guide.html"));
    let finder = Finder::new("/", urls.into(), docs.into()).unwrap();
    let query = "rust alpha bravo charlie delta echo foxtrot golf hotel";

    let (header, html) = unpack(finder.search(query));

    assert_eq!(header, format!("1 search results for : {query}"));
    assert!(html.contains("?mark=rust%20alpha%20bravo%20charlie%20delta%20echo%20foxtrot%20golf#"));
    assert!(!html.contains("hotel#"));
}
