use core::fmt::NumBuffer;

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

    #[optimize(speed)]
    pub fn write_text(&mut self, text: &str) {
        let bytes = text.as_bytes();

        self.buf.reserve(bytes.len());
        let mut start = 0;

        for (index, byte) in bytes.iter().enumerate() {
            let entity: &[u8] = match byte {
                b'&' => b"&amp;",
                b'<' => b"&lt;",
                b'>' => b"&gt;",
                b'"' => b"&quot;",
                b'\'' => b"&#39;",
                _ => continue,
            };

            self.buf.extend_from_slice(&bytes[start..index]);
            self.buf.extend_from_slice(entity);
            start = index + 1;
        }

        self.buf.extend_from_slice(&bytes[start..]);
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
