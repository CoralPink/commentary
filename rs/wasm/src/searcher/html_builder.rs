use crate::searcher::excerpt::{compute_window_from_ranges, get_hitranges};
use crate::searcher::hit_list::{Hit, HitList};

use core::fmt::NumBuffer;
use memchr::{memchr2, memchr3};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

/// Type used in the result field
type ResultFieldType = u32;
/// Size of `ResultFieldType`
const LENGTH_FIELD_SIZE: usize = std::mem::size_of::<ResultFieldType>();
/// Start position of the result data
const RESULT_DATA_OFFSET: usize = LENGTH_FIELD_SIZE * 2;

/// Buffer size multiplier for 1 search result
const BUFFER_HTML_MAGNIFICATION: usize = 1024;

/// HTML tag used to mark highlighted words.
const MARK_TAG: &[u8] = "<mark>".as_bytes();
/// HTML closing tag for highlighted words.
const MARK_TAG_END: &[u8] = "</mark>".as_bytes();

/// Percent-encoding set for URL query strings (RFC 3986-based).
/// Uses relaxed "unreserved" rules for interoperability:
/// `- . _ ~` are left unencoded.
/// Not compatible with `application/x-www-form-urlencoded`.
///
/// See also:
/// https://datatracker.ietf.org/doc/html/rfc3986
const QUERY_SET: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-').remove(b'.').remove(b'_').remove(b'~');

fn likely_safe(bytes: &[u8]) -> bool {
    memchr3(b'&', b'<', b'>', bytes).is_none() && memchr2(b'"', b'\'', bytes).is_none()
}

fn parse_uri(link_uri: &str) -> (&str, &str) {
    link_uri.split_once('#').unwrap_or((link_uri, ""))
}

fn write_encoded(buf: &mut Vec<u8>, input: &str) {
    for encoded in utf8_percent_encode(input, QUERY_SET) {
        buf.extend_from_slice(encoded.as_bytes());
    }
}

struct SearchHit<'a> {
    root_path: &'a str,
    page: &'a str,
    head: &'a str,
    normalized_terms: &'a [String],
    el: Hit<'a>,
}

pub struct HtmlBuilder {
    buf: Vec<u8>,
    num_buf: NumBuffer<usize>,
}

impl HtmlBuilder {
    pub fn new_for_results(count: usize) -> Self {
        Self {
            buf: Vec::with_capacity(count * BUFFER_HTML_MAGNIFICATION),
            num_buf: NumBuffer::new(),
        }
    }

    pub fn finish(&mut self, msg: &str) -> Box<[u8]> {
        let header = msg.as_bytes();
        let html = &self.buf;

        let mut result_buf = Vec::with_capacity(RESULT_DATA_OFFSET + header.len() + html.len());

        // 4byte : header length
        result_buf.extend(&(header.len() as ResultFieldType).to_le_bytes());
        // 4byte : html length
        result_buf.extend(&(html.len() as ResultFieldType).to_le_bytes());

        // data
        result_buf.extend(header);
        result_buf.extend(html);

        result_buf.into_boxed_slice()
    }

    pub fn clear(&mut self) {
        self.buf.clear();
    }

    /// Escapes HTML special characters: & < > " '
    fn safe_text(&mut self, text: &str) {
        let bytes = text.as_bytes();

        if likely_safe(bytes) {
            self.buf.extend_from_slice(bytes);
            return;
        }

        self.buf.reserve(text.len());

        let mut p = 0;

        while p < bytes.len() {
            // Find the earliest occurrence of any special character
            let pos1 = memchr3(b'&', b'<', b'>', &bytes[p..]);
            let pos2 = memchr2(b'"', b'\'', &bytes[p..]);

            let next = match (pos1, pos2) {
                (Some(a), Some(b)) => Some(p + a.min(b)),
                (Some(a), None) => Some(p + a),
                (None, Some(b)) => Some(p + b),
                (None, None) => None,
            };

            match next {
                Some(i) => {
                    if p < i {
                        self.buf.extend_from_slice(&bytes[p..i]);
                    }

                    match bytes[i] {
                        b'&' => self.buf.extend_from_slice(b"&amp;"),
                        b'<' => self.buf.extend_from_slice(b"&lt;"),
                        b'>' => self.buf.extend_from_slice(b"&gt;"),
                        b'"' => self.buf.extend_from_slice(b"&quot;"),
                        b'\'' => self.buf.extend_from_slice(b"&#39;"),
                        _ => unreachable!(),
                    }

                    p = i + 1;
                }
                None => {
                    if p < bytes.len() {
                        self.buf.extend_from_slice(&bytes[p..]);
                    }
                    break;
                }
            }
        }
    }

    pub fn write_highlighted_excerpt(&mut self, body: &str, normalized_terms: &[String]) {
        let hit_ranges = get_hitranges(body, normalized_terms);

        let window = compute_window_from_ranges(body, &hit_ranges);
        let (ws, we) = (window.start, window.end);

        let mut pos = ws;

        for range in &hit_ranges {
            if range.end <= ws || range.start >= we {
                continue;
            }

            let start = range.start.max(ws);
            let end = range.end.min(we);

            if pos < start {
                self.safe_text(&body[pos..start]);
            }

            self.buf.extend_from_slice(MARK_TAG);
            self.safe_text(&body[start..end]);
            self.buf.extend_from_slice(MARK_TAG_END);

            pos = end;
        }

        if pos < we {
            self.safe_text(&body[pos..we]);
        }
    }

    fn open(&mut self, tag: &str) {
        self.buf.extend_from_slice(b"<");
        self.buf.extend_from_slice(tag.as_bytes());
    }

    fn attr_num(&mut self, name: &str, value: usize) {
        self.buf.push(b' ');
        self.buf.extend_from_slice(name.as_bytes());
        self.buf.extend_from_slice(b"=\"");
        self.buf
            .extend_from_slice(value.format_into(&mut self.num_buf).as_bytes());
        self.buf.push(b'"');
    }

    fn close_open(&mut self) {
        self.buf.push(b'>');
    }

    fn end(&mut self, tag: &str) {
        self.buf.extend_from_slice(b"</");
        self.buf.extend_from_slice(tag.as_bytes());
        self.buf.push(b'>');
    }

    fn write_mark(&mut self, normalized_terms: &[String]) {
        self.buf.extend_from_slice(b"?mark=");

        let mut first = true;

        for term in normalized_terms {
            if !first {
                self.buf.extend_from_slice(b"%20");
            }
            first = false;

            write_encoded(&mut self.buf, term);
        }
    }

    fn search_result(&mut self, hit: &SearchHit) {
        let doc = hit.el.doc();

        self.open("div");

        self.buf.extend_from_slice(b" data-href=\"");
        self.safe_text(hit.root_path);
        self.safe_text(hit.page);
        self.write_mark(hit.normalized_terms);
        self.buf.push(b'#');
        self.safe_text(hit.head);
        self.buf.push(b'"');

        self.buf.extend_from_slice(b" data-page=\"");
        self.safe_text(hit.page);
        self.buf.push(b'"');

        self.buf.extend_from_slice(b" data-label=\"");
        self.safe_text(doc.breadcrumbs());
        self.buf.push(b'"');

        self.attr_num("data-score", hit.el.score);

        self.close_open();

        self.write_highlighted_excerpt(doc.body(), hit.normalized_terms);

        self.end("div");
    }

    pub fn build_search_result(
        &mut self,
        root_path: &str,
        url_table: &[String],
        results: HitList,
        normalized_terms: &[String],
    ) -> usize {
        let mut rendered = 0;

        for el in results {
            if let Some(url) = url_table.get(el.id) {
                let (page, head) = parse_uri(url);

                self.search_result(&SearchHit {
                    root_path,
                    page,
                    head,
                    normalized_terms,
                    el,
                });

                rendered += 1;
            }
        }

        rendered
    }
}

#[cfg(test)]
#[path = "../../tests/searcher/html_builder.rs"]
mod tests;
