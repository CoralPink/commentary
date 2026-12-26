use memchr::{memchr_iter, memchr2_iter};

/// Finds a substring, ignoring ASCII letter case.
#[optimize(speed)]
pub fn find_ascii_case_insensitive(text: &str, term: &str, offset: usize) -> Option<usize> {
    let term = term.as_bytes();
    let &first = term.first()?;
    let remaining = text.as_bytes().get(offset..)?;

    // Only scan positions where the entire term can still fit.
    let last_start = remaining.len().checked_sub(term.len())?;
    let candidates = &remaining[..=last_start];
    let matches = |&start: &usize| remaining[start..start + term.len()].eq_ignore_ascii_case(term);

    let relative = if first.is_ascii_alphabetic() {
        memchr2_iter(first.to_ascii_lowercase(), first.to_ascii_uppercase(), candidates).find(matches)
    } else {
        memchr_iter(first, candidates).find(matches)
    }?;

    Some(offset + relative)
}
