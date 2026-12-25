use memchr::{memchr, memchr2};

/// Finds a substring, ignoring ASCII letter case.
#[optimize(speed)]
pub fn find_ascii_case_insensitive(text: &str, term: &str, offset: usize) -> Option<usize> {
    let text_bytes = text.as_bytes();
    let term_bytes = term.as_bytes();

    if term_bytes.is_empty() || offset > text_bytes.len() || term_bytes.len() > text_bytes.len() - offset {
        return None;
    }

    let first = term_bytes[0];
    let mut search_from = offset;

    loop {
        let remaining = &text_bytes[search_from..];
        let relative = if first.is_ascii_alphabetic() {
            memchr2(first.to_ascii_lowercase(), first.to_ascii_uppercase(), remaining)
        } else {
            memchr(first, remaining)
        }?;
        let start = search_from + relative;
        let end = start.checked_add(term_bytes.len())?;

        if text
            .get(start..end)
            .is_some_and(|candidate| candidate.eq_ignore_ascii_case(term))
        {
            return Some(start);
        }

        search_from = start + 1;
        if search_from > text_bytes.len() - term_bytes.len() {
            return None;
        }
    }
}
