use js_sys::Reflect;
use wasm_bindgen::JsValue;

use crate::searcher::utils::js_object::*;

pub struct DocObject {
    pub(super) id: String,
    pub(super) body: String,
    pub(super) breadcrumbs: String,
}

impl DocObject {
    pub fn vec_from_js(docs: JsValue) -> Result<Vec<Self>, JsValue> {
        convert_js_map_to_vec(docs)?
            .into_iter()
            .map(|jsv| {
                let get_string = |key: &str| -> Result<String, JsValue> {
                    Reflect::get(&jsv, &JsValue::from_str(key))?
                        .as_string()
                        .ok_or_else(|| JsValue::from_str(&format!("Document field '{key}' must be a string")))
                };
                Ok(Self {
                    id: get_string("id")?,
                    body: get_string("body")?,
                    breadcrumbs: get_string("breadcrumbs")?,
                })
            })
            .collect()
    }

    #[cfg(test)]
    pub fn dummy(id: &str, body: &str, breadcrumbs: &str) -> Self {
        Self {
            id: id.into(),
            body: body.to_string(),
            breadcrumbs: breadcrumbs.into(),
        }
    }
}

#[cfg(test)]
#[path = "../../tests/searcher/doc.rs"]
mod tests;
