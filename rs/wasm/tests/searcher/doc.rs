use super::*;

#[test]
fn dummy_document_initializes_lowercase_search_fields() {
    let doc = DocObject::dummy("5", "Rust in WASM", "Guide » Search");

    assert_eq!(doc.id(), "5");
    assert_eq!(doc.body_lower(), "rust in wasm");
    assert_eq!(doc.breadcrumbs_lower(), "guide » search");
}

#[cfg(target_arch = "wasm32")]
#[path = "doc_wasm.rs"]
mod wasm;
