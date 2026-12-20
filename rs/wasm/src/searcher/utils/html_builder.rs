use core::fmt::NumBuffer;

use memchr::{memchr2, memchr3};

pub struct HtmlBuilder {
    buf: Vec<u8>,
    num_buf: NumBuffer<usize>,
}

impl HtmlBuilder {
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            buf: Vec::with_capacity(capacity),
            num_buf: NumBuffer::new(),
        }
    }

    pub fn clear(&mut self) {
        self.buf.clear();
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.buf
    }

    pub fn write_raw(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
    }

    pub fn write_text(&mut self, text: &str) {
        let bytes = text.as_bytes();

        if memchr3(b'&', b'<', b'>', bytes).is_none() && memchr2(b'"', b'\'', bytes).is_none() {
            self.buf.extend_from_slice(bytes);
            return;
        }

        self.buf.reserve(text.len());
        let mut position = 0;

        while position < bytes.len() {
            let ampersand = memchr3(b'&', b'<', b'>', &bytes[position..]);
            let quote = memchr2(b'"', b'\'', &bytes[position..]);

            let next = match (ampersand, quote) {
                (Some(a), Some(b)) => Some(position + a.min(b)),
                (Some(a), None) => Some(position + a),
                (None, Some(b)) => Some(position + b),
                (None, None) => None,
            };

            match next {
                Some(index) => {
                    self.buf.extend_from_slice(&bytes[position..index]);
                    match bytes[index] {
                        b'&' => self.buf.extend_from_slice(b"&amp;"),
                        b'<' => self.buf.extend_from_slice(b"&lt;"),
                        b'>' => self.buf.extend_from_slice(b"&gt;"),
                        b'"' => self.buf.extend_from_slice(b"&quot;"),
                        b'\'' => self.buf.extend_from_slice(b"&#39;"),
                        _ => unreachable!(),
                    }
                    position = index + 1;
                }
                None => {
                    self.buf.extend_from_slice(&bytes[position..]);
                    break;
                }
            }
        }
    }

    pub fn open(&mut self, tag: &str) {
        self.buf.push(b'<');
        self.buf.extend_from_slice(tag.as_bytes());
    }

    pub fn attr_num(&mut self, name: &str, value: usize) {
        self.buf.push(b' ');
        self.buf.extend_from_slice(name.as_bytes());
        self.buf.extend_from_slice(b"=\"");
        self.buf
            .extend_from_slice(value.format_into(&mut self.num_buf).as_bytes());
        self.buf.push(b'"');
    }

    pub fn close_open(&mut self) {
        self.buf.push(b'>');
    }

    pub fn end(&mut self, tag: &str) {
        self.buf.extend_from_slice(b"</");
        self.buf.extend_from_slice(tag.as_bytes());
        self.buf.push(b'>');
    }
}
