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
