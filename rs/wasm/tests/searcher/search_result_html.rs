use super::*;
use crate::searcher::doc::DocObject;
use crate::searcher::hits::HitScorer;

fn render(body: &str, terms: &[String]) -> String {
    let doc = DocObject::dummy("999", body, "dam » my");
    let mut builder = SearchResultHtmlBuilder::new_for_results(terms.len());
    builder.write_highlighted_excerpt(&doc.body, terms);

    String::from_utf8_lossy(builder.html.as_bytes()).to_string()
}

#[test]
fn test_basic_cjk() {
    let text = "桃太郎が鬼ヶ島へ行った";
    let terms = vec!["桃太郎".to_string()];

    let html = render(text, &terms);
    let hit_ranges = get_hitranges(text, &terms);

    assert!(html.contains("<mark>桃太郎</mark>"));
    assert_eq!(hit_ranges.len(), 1);
}

#[test]
fn test_multiple_cjk() {
    let text = "桃太郎と浦島太郎と金太郎が出てきた";
    let terms = vec!["桃太郎".to_string(), "浦島太郎".to_string(), "金太郎".to_string()];

    let html = render(text, &terms);
    let hit_ranges = get_hitranges(text, &terms);

    assert!(html.contains("<mark>桃太郎</mark>"));
    assert!(html.contains("<mark>浦島太郎</mark>"));
    assert!(html.contains("<mark>金太郎</mark>"));
    assert_eq!(hit_ranges.len(), 3);
}

#[test]
fn test_cjk_at_end() {
    let text = "鬼ヶ島へ行ったのは桃太郎";
    let terms = vec!["桃太郎".to_string()];

    let html = render(text, &terms);

    assert!(html.contains("<mark>桃太郎</mark>"));
}

#[test]
fn test_overlapping_terms() {
    let text = "桃太郎と桃太郎太郎";
    let terms = vec!["桃太郎".to_string(), "太郎".to_string()];

    let html = render(text, &terms);

    assert!(html.contains("<mark>桃太郎</mark>"));
    assert!(html.matches("<mark>").count() >= 2);
}

#[test]
fn test_mixed_cjk_ascii() {
    let text = "桃太郎 is a famous character in Japan";
    let terms = vec!["桃太郎".to_string(), "Japan".to_string()];

    let html = render(text, &terms);
    let hit_ranges = get_hitranges(text, &terms);

    assert!(html.contains("<mark>桃太郎</mark>"));
    assert!(html.contains("<mark>Japan</mark>"));
    assert_eq!(hit_ranges.len(), 2);
}

#[test]
fn test_multiple_occurrences() {
    let text = "桃太郎と桃太郎と桃太郎";
    let terms = vec!["桃太郎".to_string()];

    let html = render(text, &terms);
    let hit_ranges = get_hitranges(text, &terms);

    assert_eq!(html.matches("<mark>").count(), 3);
    assert_eq!(hit_ranges.len(), 3);
}

#[test]
fn test_partial_overlap_cjk() {
    let text = "漫画とマンガ";
    let terms = vec!["漫画".to_string(), "マンガ".to_string()];

    let html = render(text, &terms);
    let hit_ranges = get_hitranges(text, &terms);

    assert!(html.contains("<mark>漫画</mark>"));
    assert!(html.contains("<mark>マンガ</mark>"));
    assert_eq!(hit_ranges.len(), 2);
}

#[test]
fn test_no_hits() {
    let text = "これはテスト文章です";
    let terms: Vec<String> = vec![];

    let html = render(text, &terms);
    let hit_ranges = get_hitranges(text, &terms);

    assert_eq!(html, text);
    assert_eq!(hit_ranges.len(), 0);
}

#[test]
fn escapes_html_special_characters_in_excerpt_text() {
    let html = render("a<&>\"'b", &[]);

    assert_eq!(html, "a&lt;&amp;&gt;&quot;&#39;b");
}

#[test]
fn finish_encodes_header_and_html_lengths_before_payloads() {
    let mut builder = SearchResultHtmlBuilder::new_for_results(1);
    builder.write_highlighted_excerpt("rust", &["rust".into()]);

    let result = builder.finish("1 result");
    let header_len = u32::from_le_bytes(result[0..4].try_into().unwrap()) as usize;
    let html_len = u32::from_le_bytes(result[4..8].try_into().unwrap()) as usize;
    let header_start = 8;
    let html_start = header_start + header_len;

    assert_eq!(&result[header_start..html_start], b"1 result");
    assert_eq!(&result[html_start..], b"<mark>rust</mark>");
    assert_eq!(html_len, result.len() - html_start);
}

#[test]
fn clear_reuses_builder_without_leaking_previous_html() {
    let mut builder = SearchResultHtmlBuilder::new_for_results(1);
    builder.write_highlighted_excerpt("rust", &["rust".into()]);
    builder.clear();
    builder.write_highlighted_excerpt("wasm", &["wasm".into()]);

    assert_eq!(String::from_utf8_lossy(builder.html.as_bytes()), "<mark>wasm</mark>");
}

#[test]
fn renders_result_links_labels_scores_and_encoded_mark_terms() {
    let docs = [DocObject::dummy("0", "rust & <unsafe>", "Manual <Root>")];
    let urls = vec!["guide.html#intro".to_string()];
    let terms = vec!["rust".to_string()];
    let hits = HitScorer::new(&terms).compute(docs.iter());
    let mut builder = SearchResultHtmlBuilder::new_for_results(1);

    let rendered = builder.build_search_result("/root/", &urls, hits, &terms);
    let html = String::from_utf8_lossy(builder.html.as_bytes());

    assert_eq!(rendered, 1);
    assert!(html.contains("data-href=\"/root/guide.html?mark=rust#intro\""));
    assert!(html.contains("data-page=\"guide.html\""));
    assert!(html.contains("data-label=\"Manual &lt;Root&gt;\""));
    assert!(html.contains("data-score=\""));
    assert!(html.contains("<mark>rust</mark> &amp; &lt;unsafe"));
}

#[test]
fn skips_hits_without_a_corresponding_url() {
    let docs = [DocObject::dummy("4", "rust", "Manual")];
    let urls = vec!["guide.html".to_string()];
    let terms = vec!["rust".to_string()];
    let hits = HitScorer::new(&terms).compute(docs.iter());
    let mut builder = SearchResultHtmlBuilder::new_for_results(1);

    assert_eq!(builder.build_search_result("/", &urls, hits, &terms), 0);
    assert!(builder.html.as_bytes().is_empty());
}

#[test]
fn percent_encodes_query_terms_using_rfc3986_unreserved_characters() {
    let mut builder = SearchResultHtmlBuilder::new_for_results(1);
    builder.write_mark(&["c++".into(), "東京".into()]);

    assert_eq!(builder.html.as_bytes(), b"?mark=c%2B%2B%20%E6%9D%B1%E4%BA%AC");
}

#[test]
fn parses_page_and_optional_anchor_from_urls() {
    assert_eq!(parse_uri("guide.html#intro"), ("guide.html", "intro"));
    assert_eq!(parse_uri("guide.html"), ("guide.html", ""));
}
