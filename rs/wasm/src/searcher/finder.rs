///
/// The finder module provides WebAssembly-based search functionality.
///
/// It includes methods for initializing the searcher, executing searches,
/// perfrom a search, and return the serch results as an HTML string.
///
use crate::searcher::constants::*;
use crate::searcher::doc::DocObject;
use crate::searcher::hits::HitScorer;
use crate::searcher::search_result_html::SearchResultHtmlBuilder;

use js_sys::Array;
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Finder {
    root_path: String,
    url_table: Vec<String>,
    store_doc: Vec<DocObject>,
    result_html_builder: RefCell<SearchResultHtmlBuilder>,
}

#[wasm_bindgen]
impl Finder {
    #[wasm_bindgen(constructor)]
    pub fn new(root_path: &str, doc_urls: JsValue, docs: JsValue) -> Result<Finder, JsValue> {
        Ok(Self {
            root_path: root_path.to_string(),
            url_table: {
                if !Array::is_array(&doc_urls) {
                    return Err(JsValue::from_str("Failed to convert doc_urls"));
                }
                Array::from(&doc_urls)
                    .iter()
                    .map(|url| {
                        url.as_string()
                            .ok_or_else(|| JsValue::from_str("Failed to convert doc_urls"))
                    })
                    .collect::<Result<Vec<_>, _>>()?
            },
            store_doc: DocObject::vec_from_js(docs)?,
            result_html_builder: RefCell::new(SearchResultHtmlBuilder::new_for_results(LIMIT_RESULTS)),
        })
    }

    pub fn search(&self, value: &str) -> Box<[u8]> {
        let normalized_terms: Vec<String> = value
            .split_whitespace()
            .take(SEARCH_TERM_MAX)
            .map(str::to_ascii_lowercase)
            .collect();

        let results = HitScorer::new(&normalized_terms).compute(self.store_doc.iter());

        let mut builder = self.result_html_builder.borrow_mut();
        builder.clear();

        let result_count = builder.build_search_result(&self.root_path, &self.url_table, results, &normalized_terms);

        let message = if result_count == 0 {
            let query = value.trim();

            if query.is_empty() {
                String::new()
            } else {
                format!("0 search results for : {query}")
            }
        } else {
            let result_label = if result_count == 1 { "result" } else { "results" };

            format!("{result_count} search {result_label}")
        };

        builder.finish(&message)
    }
}

#[cfg(test)]
#[path = "../../tests/searcher/finder.rs"]
mod tests;
