use super::*;

#[test]
fn dummy_document_preserves_original_case() {
    let doc = DocObject::dummy("5", "Rust in WASM", "Guide » Search");

    assert_eq!(doc.id, "5");
    assert_eq!(doc.body, "Rust in WASM");
    assert_eq!(doc.breadcrumbs, "Guide » Search");
}

#[cfg(target_arch = "wasm32")]
#[path = "doc_wasm.rs"]
mod wasm;
