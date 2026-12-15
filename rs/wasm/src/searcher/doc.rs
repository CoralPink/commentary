use crate::searcher::utils::js_object::*;

use js_sys::Reflect;
use wasm_bindgen::JsValue;

pub struct DocObject {
    pub(super) id: String,
    pub(super) body: String,
    pub(super) breadcrumbs: String,
    pub(super) body_lower: String,
    pub(super) breadcrumbs_lower: String,
}

impl DocObject {
    fn initialize(mut self) -> Self {
        self.body_lower = self.body.to_lowercase();
        self.breadcrumbs_lower = self.breadcrumbs.to_lowercase();

        self
    }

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
                    body_lower: String::new(),
                    breadcrumbs_lower: String::new(),
                }
                .initialize())
            })
            .collect()
    }

    #[cfg(test)]
    pub fn dummy(id: &str, body: &str, breadcrumbs: &str) -> Self {
        let s = Self {
            id: id.into(),
            body: body.to_string(),
            breadcrumbs: breadcrumbs.into(),
            body_lower: String::new(),
            breadcrumbs_lower: String::new(),
        };

        s.initialize()
    }
}

#[cfg(test)]
#[path = "../../tests/searcher/doc.rs"]
mod tests;
