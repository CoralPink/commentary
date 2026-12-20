use js_sys::{Object, Reflect};
use wasm_bindgen::JsValue;
use wasm_bindgen_test::*;

use super::super::*;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn converts_object_values_to_a_vector_in_key_order() {
    let object = Object::new();
    Reflect::set(&object, &JsValue::from_str("first"), &JsValue::from_str("one")).unwrap();
    Reflect::set(&object, &JsValue::from_str("second"), &JsValue::from_str("two")).unwrap();

    let values = convert_js_map_to_vec(object.into()).unwrap();

    assert_eq!(values.len(), 2);
    assert_eq!(values[0].as_string().as_deref(), Some("one"));
    assert_eq!(values[1].as_string().as_deref(), Some("two"));
}

#[wasm_bindgen_test]
fn rejects_values_that_cannot_be_converted_to_objects() {
    let err = convert_js_map_to_vec(JsValue::NULL).unwrap_err();
    assert_eq!(err.as_string().as_deref(), Some("Failed to convert to Object"));
}
