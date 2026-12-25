use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

use crate::searcher::{
    excerpt::{compute_window_from_ranges, get_hitranges},
    hits::{Hit, HitList},
    utils::html_builder::HtmlBuilder,
};

/// Type used in the result field.
type ResultFieldType = u32;
const LENGTH_FIELD_SIZE: usize = std::mem::size_of::<ResultFieldType>();
const RESULT_DATA_OFFSET: usize = LENGTH_FIELD_SIZE * 2;
const BUFFER_HTML_MAGNIFICATION: usize = 1024;

const MARK_TAG: &[u8] = b"<mark>";
const MARK_TAG_END: &[u8] = b"</mark>";
const QUERY_SET: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-').remove(b'.').remove(b'_').remove(b'~');

fn parse_uri(link_uri: &str) -> (&str, &str) {
    link_uri.split_once('#').unwrap_or((link_uri, ""))
}

struct SearchHit<'a> {
    root_path: &'a str,
    page: &'a str,
    head: &'a str,
    normalized_terms: &'a [String],
    mark: &'a str,
    hit: Hit<'a>,
}

pub struct SearchResultHtmlBuilder {
    html: HtmlBuilder,
}

impl SearchResultHtmlBuilder {
    pub fn new_for_results(count: usize) -> Self {
        Self {
            html: HtmlBuilder::with_capacity(count * BUFFER_HTML_MAGNIFICATION),
        }
    }

    pub fn clear(&mut self) {
        self.html.clear();
    }

    pub fn write_highlighted_excerpt(&mut self, body: &str, normalized_terms: &[String]) {
        let hit_ranges = get_hitranges(body, normalized_terms);
        let window = compute_window_from_ranges(body, &hit_ranges);
        let (window_start, window_end) = (window.start, window.end);
        let mut position = window_start;

        for range in &hit_ranges {
            if range.end <= window_start || range.start >= window_end {
                continue;
            }

            let start = range.start.max(window_start);
            let end = range.end.min(window_end);

            if position < start {
                self.html.write_text(&body[position..start]);
            }

            self.html.write_raw(MARK_TAG);
            self.html.write_text(&body[start..end]);
            self.html.write_raw(MARK_TAG_END);
            position = end;
        }

        if position < window_end {
            self.html.write_text(&body[position..window_end]);
        }
    }

    fn encode_mark(normalized_terms: &[String]) -> String {
        let mut mark = String::from("?mark=");
        for (index, term) in normalized_terms.iter().enumerate() {
            if index > 0 {
                mark.push_str("%20");
            }
            mark.extend(utf8_percent_encode(term, QUERY_SET));
        }
        mark
    }

    fn search_result(&mut self, hit: &SearchHit) {
        let doc = hit.hit.doc;

        self.html.open("div");
        self.html.write_raw(b" data-href=\"");
        self.html.write_text(hit.root_path);
        self.html.write_text(hit.page);
        self.html.write_raw(hit.mark.as_bytes());
        self.html.write_raw(b"#");
        self.html.write_text(hit.head);
        self.html.write_raw(b"\"");

        self.html.write_raw(b" data-page=\"");
        self.html.write_text(hit.page);
        self.html.write_raw(b"\"");

        self.html.write_raw(b" data-label=\"");
        self.html.write_text(&doc.breadcrumbs);
        self.html.write_raw(b"\"");

        self.html.attr_num("data-score", hit.hit.score);
        self.html.close_open();
        self.write_highlighted_excerpt(&doc.body, hit.normalized_terms);
        self.html.end("div");
    }

    pub fn build_search_result(
        &mut self,
        root_path: &str,
        url_table: &[String],
        results: HitList,
        normalized_terms: &[String],
    ) -> usize {
        let mut rendered = 0;
        let mut mark = None;

        for hit in results {
            if let Some(url) = url_table.get(hit.id) {
                let (page, head) = parse_uri(url);
                self.search_result(&SearchHit {
                    root_path,
                    page,
                    head,
                    normalized_terms,
                    mark: mark.get_or_insert_with(|| Self::encode_mark(normalized_terms)),
                    hit,
                });
                rendered += 1;
            }
        }

        rendered
    }

    pub fn finish(&mut self, message: &str) -> Box<[u8]> {
        let header = message.as_bytes();
        let html = self.html.as_bytes();
        let mut result = Vec::with_capacity(RESULT_DATA_OFFSET + header.len() + html.len());

        result.extend(&(header.len() as ResultFieldType).to_le_bytes());
        result.extend(&(html.len() as ResultFieldType).to_le_bytes());
        result.extend(header);
        result.extend(html);
        result.into_boxed_slice()
    }
}

#[cfg(test)]
#[path = "../../tests/searcher/search_result_html.rs"]
mod tests;
