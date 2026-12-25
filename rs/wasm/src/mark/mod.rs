use bumpalo::{Bump, collections::Vec as BumpVec};
use js_sys::{Array, Object, Reflect};
use unicode_segmentation::UnicodeSegmentation;
use wasm_bindgen::prelude::*;

const HAD_MATCH_PROPERTY: &str = "hadMatch";

/// Approximate number of bytes per result range when reserving range storage.
const RANGE_INDEX_ROUGH_GUIDE: usize = 64;

struct Utf16Range {
    start: usize,
    end: usize,
    #[cfg(test)]
    matched: String,
}

fn create_index_map(text: &str) -> Vec<usize> {
    let v_size = text.len() + 1;

    let mut v: Vec<usize> = Vec::with_capacity(v_size);
    let spare = v.spare_capacity_mut();

    let mut utf16_idx = 0;
    let mut byte_idx = 0;

    for c in text.chars() {
        let utf8_len = c.len_utf8();

        for i in 0..utf8_len {
            spare[byte_idx + i].write(utf16_idx);
        }

        byte_idx += utf8_len;

        // In UTF-16, characters with codes U+10000 and higher are represented as surrogate pairs
        utf16_idx += if c as u32 >= 0x10000 { 2 } else { 1 };
    }

    spare[byte_idx].write(utf16_idx);

    // SAFETY: All positions 0..v_size are initialized:
    // - The inner loop writes spare[byte_idx + i] for each byte of every character
    // - After the loop, byte_idx == text.len() and spare[byte_idx] is written explicitly
    // - Thus all v_size (= text.len() + 1) elements are initialized before set_len
    unsafe {
        v.set_len(v_size);
    }

    v
}

fn merge_ranges(range: BumpVec<Utf16Range>) -> Vec<Utf16Range> {
    let mut merged: Vec<Utf16Range> = Vec::with_capacity(range.len());

    for r in range {
        if let Some(last) = merged.last_mut()
            && r.start <= last.end
        {
            last.end = last.end.max(r.end);
            continue;
        }
        merged.push(r);
    }

    merged
}

fn get_sentences_with_offsets<F>(terms: &[String], text: &str, mut to_utf16: F) -> Vec<Utf16Range>
where
    F: FnMut(usize) -> usize,
{
    let bump = Bump::new();
    let mut range = BumpVec::with_capacity_in((text.len() / RANGE_INDEX_ROUGH_GUIDE).max(1), &bump);

    let mut cursor = 0;

    for sentence in text.unicode_sentences() {
        let Some(rel) = text[cursor..].find(sentence) else {
            continue;
        };

        let p = cursor + rel;

        cursor = p + sentence.len();

        let start = to_utf16(p);
        let end = to_utf16(cursor);

        let lower = sentence.to_lowercase();
        if terms.iter().any(|term| lower.contains(term)) {
            range.push(Utf16Range {
                start,
                end,
                #[cfg(test)]
                matched: sentence.to_string(),
            });
        }
    }

    merge_ranges(range)
}

fn get_sentences(terms: &[String], text: &str) -> Vec<Utf16Range> {
    let mut last_byte_idx = 0;
    let mut utf16_idx = 0;

    get_sentences_with_offsets(terms, text, |byte_idx| {
        utf16_idx += text[last_byte_idx..byte_idx].encode_utf16().count();
        last_byte_idx = byte_idx;
        utf16_idx
    })
}

fn get_range(terms: &[String], text: &str, index_map: &[usize]) -> Vec<Utf16Range> {
    let lower_text = text.to_lowercase();
    let mut range = Vec::with_capacity((index_map.len() / RANGE_INDEX_ROUGH_GUIDE).max(1));

    for x in terms {
        let mut pos = 0;

        while let Some(found) = lower_text[pos..].find(x) {
            let byte_start = pos + found;
            let byte_end = byte_start + x.len();

            range.push(Utf16Range {
                start: index_map[byte_start],
                end: index_map[byte_end],
                #[cfg(test)]
                matched: text[byte_start..byte_end].to_string(),
            });

            pos = byte_end;
        }
    }

    range.sort_unstable_by_key(|r| r.start);

    range
}

fn validate_input(term: &str, text: &str) -> Result<(), JsValue> {
    if term.trim().is_empty() {
        return Err(JsValue::from_str("mark: term must not be empty"));
    }
    if text.is_empty() {
        return Err(JsValue::from_str("mark: text must not be empty"));
    }

    Ok(())
}

fn build_match_result<F>(term: &str, text: &str, matcher: F) -> Result<JsValue, JsValue>
where
    F: Fn(&[String], &str) -> Vec<Utf16Range>,
{
    validate_input(term, text)?;

    let terms: Vec<String> = term.split_whitespace().map(|t| t.to_lowercase()).collect();

    let result = Object::new();
    let ranges = Array::new();

    for range in matcher(&terms, text) {
        let item = Object::new();
        Reflect::set(
            &item,
            &JsValue::from_str("start"),
            &JsValue::from_f64(range.start as f64),
        )?;
        Reflect::set(&item, &JsValue::from_str("end"), &JsValue::from_f64(range.end as f64))?;
        ranges.push(item.as_ref());
    }

    Reflect::set(&result, &JsValue::from_str("index"), ranges.as_ref())?;
    Reflect::set(
        &result,
        &JsValue::from_str(HAD_MATCH_PROPERTY),
        &JsValue::from_bool(ranges.length() != 0),
    )?;

    Ok(result.into())
}

// NOTE: Not currently in use
//#[wasm_bindgen]
pub fn get_match_range(term: &str, text: &str) -> Result<JsValue, JsValue> {
    build_match_result(term, text, |terms, text| {
        get_range(terms, text, &create_index_map(text))
    })
}

#[wasm_bindgen]
pub fn get_match_sentences(term: &str, text: &str) -> Result<JsValue, JsValue> {
    build_match_result(term, text, get_sentences)
}

#[cfg(test)]
#[allow(dead_code)]
#[path = "../../tests/mark/mod.rs"]
mod tests;
