use super::super::*;
use js_sys::{Object, Reflect};
use wasm_bindgen::JsValue;
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

fn make_doc(id: &str, body: &str, breadcrumbs: &str) -> Object {
    let doc = Object::new();
    Reflect::set(&doc, &JsValue::from_str("id"), &JsValue::from_str(id)).unwrap();
    Reflect::set(&doc, &JsValue::from_str("body"), &JsValue::from_str(body)).unwrap();
    Reflect::set(&doc, &JsValue::from_str("breadcrumbs"), &JsValue::from_str(breadcrumbs)).unwrap();
    doc
}

#[wasm_bindgen_test]
fn converts_object_map_to_documents_and_computes_lowercase_fields() {
    let docs = Object::new();
    let doc = make_doc("7", "Rust Search", "Guide » Rust");
    Reflect::set(&docs, &JsValue::from_str("7"), doc.as_ref()).unwrap();

    let parsed = DocObject::vec_from_js(docs.into()).unwrap();

    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].id(), "7");
    assert_eq!(parsed[0].body_lower(), "rust search");
    assert_eq!(parsed[0].breadcrumbs_lower(), "guide » rust");
}

#[wasm_bindgen_test]
fn rejects_non_object_document_collections_and_malformed_documents() {
    let not_object = DocObject::vec_from_js(JsValue::NULL).err().unwrap();
    assert!(not_object.as_string().unwrap().contains("Failed to convert to Object"));

    let docs = Object::new();
    let incomplete = Object::new();
    Reflect::set(&docs, &JsValue::from_str("0"), incomplete.as_ref()).unwrap();
    assert!(DocObject::vec_from_js(docs.into()).is_err());
}
