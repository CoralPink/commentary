use core::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

use crate::searcher::{constants::*, matching::find_ascii_case_insensitive};

/// Default importance for normal words.
const IMPORTANCE_DEFAULT: u16 = 8;
/// Importance for the first word of a text.
const IMPORTANCE_FIRST_WORD: u16 = 32;
/// Importance for matched search terms.
const IMPORTANCE_MATCH: u16 = 160;

/// rough guide to the number of ranges
const RANGES_ROUGH_GUIDE: usize = 8;

/// Track the highest-scoring window, keeping the earliest one on ties.
/// Only the outgoing scores and the byte positions of possible starts are needed.
#[optimize(speed)]
pub fn compute_window_from_ranges(body: &str, hit_ranges: &[Range<usize>]) -> Range<usize> {
    let mut starts = [0usize; TEASER_WORD_COUNT];
    let mut scores = [0u16; TEASER_WORD_COUNT];
    let mut score = 0u16;
    let mut best_score = 0;
    let mut best = 0..0;
    let mut best_end = 0;
    let last_hit_end = hit_ranges.last().map_or(0, |range| range.end);
    let mut hit_range_idx = 0;

    for (i, (position, text)) in body.unicode_word_indices().enumerate() {
        let end = position + text.len();

        while hit_range_idx < hit_ranges.len() && hit_ranges[hit_range_idx].end <= position {
            hit_range_idx += 1;
        }

        let mut importance = if position == 0 {
            IMPORTANCE_FIRST_WORD
        } else {
            IMPORTANCE_DEFAULT
        };

        if hit_ranges
            .get(hit_range_idx)
            .is_some_and(|range| range.start < end && range.end > position)
        {
            importance = IMPORTANCE_MATCH;
        }

        let slot = i % TEASER_WORD_COUNT;
        score = score - scores[slot] + importance;
        scores[slot] = importance;
        starts[slot] = position;

        if score > best_score {
            best_score = score;
            let first = (i + 1).saturating_sub(TEASER_WORD_COUNT);
            best = starts[first % TEASER_WORD_COUNT]..end;
            best_end = i + 1;
        } else if best_end == i && importance == IMPORTANCE_MATCH {
            // Preserve consecutive matches beyond the selected window.
            best.end = end;
            best_end += 1;
        }

        // Once the window is full and all hits are behind us, only minimum-score
        // words remain. They cannot improve the score or extend a matching run.
        if i + 1 >= TEASER_WORD_COUNT && end >= last_hit_end {
            break;
        }
    }

    best
}

/// Computes and merges byte ranges for all search term matches in the document body.
///
/// This function performs substring search for each normalized term and converts
/// matches into byte ranges. It then merges overlapping or adjacent ranges
/// into a single continuous set of ranges.
///
/// # Algorithm
/// 1. Iterate over each search term
/// 2. Find all occurrences in the document body
/// 3. Convert each match into a byte range
/// 4. Sort ranges by start position
/// 5. Merge overlapping or contiguous ranges
///
/// # Returns
/// A vector of merged, non-overlapping byte ranges representing all matches.
///
/// # Complexity
/// - Worst case: O(n * m) for search (n = text length, m = number of terms)
/// - Merge step: O(k log k), where k is number of matches
///
/// # Notes
/// This function is used as the foundation for highlight detection
/// before token-level scoring and window extraction.
#[optimize(speed)]
pub fn get_hitranges(body: &str, normalized_terms: &[String]) -> Vec<Range<usize>> {
    let mut vec = Vec::with_capacity(normalized_terms.len() * RANGES_ROUGH_GUIDE);

    for term in normalized_terms {
        if term.is_empty() {
            continue;
        }

        let mut offset = 0;

        while let Some(start) = find_ascii_case_insensitive(body, term, offset) {
            let end = start + term.len();

            vec.push(start..end);
            offset = end;
        }
    }

    vec.sort_unstable_by_key(|r| (r.start, r.end));

    let mut merged_len = 0;

    for read_idx in 0..vec.len() {
        let start = vec[read_idx].start;
        let end = vec[read_idx].end;

        if merged_len > 0 && start <= vec[merged_len - 1].end {
            vec[merged_len - 1].end = vec[merged_len - 1].end.max(end);
        } else {
            vec.swap(merged_len, read_idx);
            merged_len += 1;
        }
    }

    vec.truncate(merged_len);
    vec
}

#[cfg(test)]
#[path = "../../tests/searcher/excerpt.rs"]
mod tests;
