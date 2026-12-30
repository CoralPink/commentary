use super::*;

#[test]
fn test_window_basic() {
    let text = "A B C 桃太郎 D E F";
    let terms = vec!["桃太郎".to_string()];

    let ranges = get_hitranges(text, &terms);
    let window = compute_window_from_ranges(text, &ranges);

    assert!(text[window.clone()].contains("桃太郎"));
}

#[test]
fn empty_body_returns_empty_window() {
    assert_eq!(compute_window_from_ranges("", &[]), 0..0);
}

#[test]
fn hit_ranges_are_sorted_and_overlapping_ranges_are_merged() {
    let ranges = get_hitranges("one two one", &["two".into(), "one".into()]);

    assert_eq!(ranges, vec![0..3, 4..7, 8..11]);

    let overlapping = get_hitranges("abcdef", &["abc".into(), "bcd".into(), "def".into()]);
    assert_eq!(overlapping, vec![0..6]);
}

#[test]
fn empty_terms_are_ignored() {
    assert!(get_hitranges("some text", &[String::new()]).is_empty());
}

#[test]
fn excerpt_window_uses_byte_ranges_for_multibyte_text() {
    let body = "前文を読んでから桃太郎の話を読む";
    let ranges = get_hitranges(body, &["桃太郎".into()]);
    let window = compute_window_from_ranges(body, &ranges);

    assert!(body[window].contains("桃太郎"));
}

#[test]
fn no_hits_keep_the_first_full_window() {
    let body = "word ".repeat(TEASER_WORD_COUNT + 1);
    assert_eq!(compute_window_from_ranges(&body, &[]), 0..5 * TEASER_WORD_COUNT - 1);
}

#[test]
fn a_late_hit_moves_the_window_after_multiple_wraps() {
    let prefix = "a ".repeat(TEASER_WORD_COUNT * 2);
    let body = format!("{prefix}🦀 Rust tail");
    let ranges = get_hitranges(&body, &["rust".into()]);
    let window = compute_window_from_ranges(&body, &ranges);
    assert_eq!(window.start, prefix.len() - 2 * (TEASER_WORD_COUNT - 1));
    assert_eq!(window.end, body.find(" tail").unwrap());
}

#[test]
fn tied_windows_extend_only_through_consecutive_matches() {
    let run = "hit ".repeat(TEASER_WORD_COUNT + 3);
    let body = format!("{run}gap hit");
    let ranges = get_hitranges(&body, &["hit".into()]);
    assert_eq!(compute_window_from_ranges(&body, &ranges), 0..run.len() - 1);
}
