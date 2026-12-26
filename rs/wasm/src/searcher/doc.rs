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
        let docs = convert_js_map_to_vec(docs)?;
        let string_field = |name: &'static str| {
            let key = JsValue::from_str(name);
            move |doc: &JsValue| {
                Reflect::get(doc, &key)?
                    .as_string()
                    .ok_or_else(|| JsValue::from_str(&format!("Document field '{name}' must be a string")))
            }
        };
        let id = string_field("id");
        let body = string_field("body");
        let breadcrumbs = string_field("breadcrumbs");

        docs.into_iter()
            .map(|doc| {
                Ok(Self {
                    id: id(&doc)?,
                    body: body(&doc)?,
                    breadcrumbs: breadcrumbs(&doc)?,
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
