use std::path::Path;

use mdbook_marginalia::replacing;
use mdbook_preprocessor::book::{Book, BookItem, Chapter};
use pretty_assertions::assert_eq;

fn transform(source: &str) -> String {
    let mut book = Book::new();
    book.push_item(BookItem::Chapter(Chapter::new(
        "Test",
        source.to_owned(),
        Path::new("test.md"),
        vec![],
    )));
    let book = replacing(book).unwrap();
    let Some(BookItem::Chapter(chapter)) = book.iter().next() else {
        panic!("expected a chapter");
    };
    chapter.content.clone()
}

#[test]
fn mixed_references_in_reading_order() {
    assert_eq!(
        transform(include_str!("fixtures/test.md")).trim(),
        include_str!("fixtures/ok.md").trim()
    );
}

#[test]
fn skip_literal_references() {
    let source = r"inline <code>[^a]</code> \[^a] `[^a]` [^missing]

```rust
[^a]
```

<div>
<pre>[^a]</pre><script>[^a]</script>
<style>[^a]</style>\[^a] [^missing]
</div>

";
    assert_eq!(transform(&format!("{source}[^a]: unused\n")), source);
}

#[test]
fn preserves_text_without_resolvable_notes() {
    for source in [
        "",
        "🪶 **本文**\r\n\r\n",
        "{{footnote: legacy}}",
        "[^missing]",
        "<div>[^missing]</div>\n",
    ] {
        assert_eq!(transform(source), source);
    }
}

#[test]
fn html_only_reference_keeps_surrounding_markup() {
    let result = transform("<div class=\"song\">\n歌詞[^注釈]の続き\n</div>\n\n[^注釈]: 解説");
    assert!(result.starts_with("<div class=\"song\">\n歌詞<sup class=\"ft-reference\">"));
    assert!(result.contains("</sup>の続き\n</div>"));
    assert!(result.contains("<p>解説</p>"));
    assert!(!result.contains("[^注釈]"));
}

#[test]
fn skips_multiline_attributes_and_comments_but_resumes_in_text() {
    let prefix = r#"<div title="one >
[^a]" data-note='[^a]'>
<!--
[^a]
-->
<span>visible"#;
    let result = transform(&format!("{prefix}[^a]</span>\n</div>\n\n[^a]: note"));
    assert!(result.starts_with(&format!("{prefix}<sup")));
    assert_eq!(result.matches("<button ").count(), 1);
}

#[test]
fn protected_html_elements_end_at_their_closing_tags() {
    for tag in ["PRE", "code", "Script", "style", "textarea"] {
        let prefix = format!("<div>\n<{tag}>[^a]</{tag}>");
        let result = transform(&format!("{prefix}[^a]\n</div>\n\n[^a]: note"));
        assert!(result.starts_with(&format!("{prefix}<sup")), "{tag}: {result}");
        assert_eq!(result.matches("<button ").count(), 1);
    }
}

#[test]
fn html_escapes_depend_on_backslash_parity() {
    let result = transform(
        r"<div>
\[^a] \\[^a] \\\[^a]
</div>

[^a]: note",
    );
    assert!(result.contains(r"\[^a] \\<sup"));
    assert!(result.contains(r"</sup> \\\[^a]"));
    assert_eq!(result.matches("<button ").count(), 1);
}

#[test]
fn repeated_labels_share_a_definition_and_have_unique_buttons() {
    let result = transform("[^Note][^note]\n\n<div>[^NOTE]</div>\n\n[^note]: shared");
    for id in ["to-ft-1", "to-ft-1-2", "to-ft-1-3"] {
        assert_eq!(result.matches(&format!("id=\"{id}\"")).count(), 1);
    }
    assert_eq!(result.matches("data-href=\"#ft-1\"").count(), 3);
    assert_eq!(result.matches("<aside ").count(), 1);
    assert!(result.contains("href=\"#to-ft-1\""));
}

#[test]
fn undefined_and_unused_labels_do_not_consume_numbers() {
    let result = transform("<div>[^missing] [^used]</div>\n\n[^unused]: hidden\n[^used]: shown");
    assert!(result.starts_with("<div>[^missing] <sup"));
    assert!(result.contains("id=\"ft-1\""));
    assert!(result.contains("<p>shown</p>"));
    assert!(!result.contains("hidden"));
    assert!(!result.contains("ft-2"));
}

#[test]
fn definition_before_reference_preserves_paragraph_boundary() {
    for ending in ["", "\n"] {
        let result = transform(&format!("[^a]: note\n\nBefore[^a] after{ending}"));
        assert!(result.starts_with("Before<sup"));
        assert!(result.contains("</sup> after\n\n<aside"));
    }
}

#[test]
fn renders_markdown_tables_and_escaped_code_in_definitions() {
    let result = transform("Text[^a]\n\n[^a]: ~~old~~ `<tag>`\n\n    | Key |\n    | --- |\n    | Value |");
    assert!(result.contains("<del>old</del> <code>&lt;tag&gt;</code>"));
    assert!(result.contains("<th>Key</th>"));
    assert!(result.contains("<td>Value</td>"));
}

#[test]
fn second_pass_preserves_generated_markup() {
    let result = transform(include_str!("fixtures/test.md"));
    assert_eq!(transform(&result), result);
}

#[test]
fn nested_chapters_have_independent_definitions_and_numbering() {
    let mut book = Book::new();
    let mut parent = Chapter::new(
        "Parent",
        "A[^x] B[^y]\n\n[^x]: first\n[^y]: parent".into(),
        Path::new("parent.md"),
        vec![],
    );
    parent.sub_items.push(BookItem::Chapter(Chapter::new(
        "Child",
        "C[^y] [^x]\n\n[^y]: child".into(),
        Path::new("child.md"),
        vec!["Parent".into()],
    )));
    book.push_item(BookItem::Chapter(parent));
    let book = replacing(book).unwrap();
    let mut chapters = book.iter().filter_map(|item| match item {
        BookItem::Chapter(chapter) => Some(&chapter.content),
        _ => None,
    });
    let parent = chapters.next().unwrap();
    let child = chapters.next().unwrap();
    assert!(parent.contains("id=\"ft-2\""));
    assert!(parent.contains("<p>parent</p>"));
    assert!(child.contains("id=\"ft-1\""));
    assert!(child.contains("<p>child</p>"));
    assert!(child.contains("[^x]"));
    assert!(!child.contains("ft-2"));
}

fn chapter(path: &str, source: &str) -> Chapter {
    Chapter::new(path, source.to_owned(), Path::new(path), vec![])
}

fn error_report(source: &str) -> String {
    let mut book = Book::new();
    book.push_item(BookItem::Chapter(chapter("test.md", source)));
    replacing(book).unwrap_err().to_string()
}

#[test]
fn reports_all_positions_in_reading_order_across_nested_chapters() {
    let mut book = Book::new();
    let mut parent = chapter(
        "a.md",
        "見出し\r\n\r\n🪶[日本[^注]](url)\r\n![絵[^注]](pic)\r\n\r\n[^注]: 説明",
    );
    parent.sub_items.push(BookItem::Chapter(chapter(
        "sub/b.md",
        "<div>\n<A href='url'><em>[^b]</em></A>\n</div>\n\n[^b]: note",
    )));
    book.push_item(BookItem::Chapter(parent));
    book.push_item(BookItem::Chapter(chapter("c.md", "OK[^c]\n\n[^c]: valid")));
    book.push_item(BookItem::Chapter(chapter(
        "d.md",
        "text <a href='x'>[^d]</a>\n\n[^d]: note",
    )));
    assert_eq!(
        replacing(book).unwrap_err().to_string(),
        "error: footnote reference [^注] is not allowed inside a link
  --> a.md:3:5

error: footnote reference [^注] is not allowed inside an image
  --> a.md:4:4

error: footnote reference [^b] is not allowed inside a link
  --> sub/b.md:2:19

error: footnote reference [^d] is not allowed inside a link
  --> d.md:1:18

error: aborting due to 4 previous errors"
    );
}

#[test]
fn distinguishes_nested_images_and_reference_style_links() {
    let report = error_report("[![alt[^a]](pic)](url) [text[^b][^b]][target]\n\n[target]: /dest\n[^a]: A\n[^b]: B");
    assert!(report.contains("[^a] is not allowed inside an image"), "{report}");
    assert_eq!(report.matches("[^b] is not allowed inside a link").count(), 2);
}

#[test]
fn rejects_invalid_links_inside_note_bodies() {
    let report = error_report("Text[^x]\n\n[^x]: [text[^n]](url)\n[^n]: other");
    assert!(report.contains("test.md:3:12"), "{report}");
    assert!(report.ends_with("1 previous error"));
}

#[test]
fn ignores_literals_and_allows_references_after_closing_tags() {
    let result = transform(
        r#"[link](url)[^n] ![alt](pic)[^n]
[`[^n]` and \[^n]](url)

<div>
<a href="x" title="[^n]"><code>[^n]</code><!-- [^n] -->\[^n]</a>[^n]
<img alt="[^n]">
</div>

[^n]: note"#,
    );
    assert_eq!(result.matches("<button ").count(), 3);
}

#[test]
fn nested_code_does_not_create_an_unused_note() {
    let source = "<div><code><code>x</code>[^n]</code></div>\n\n";
    assert_eq!(transform(&format!("{source}[^n]: hidden")), source);
}

#[test]
fn nested_protected_elements_resume_only_after_the_outer_close() {
    for prefix in [
        "<div><code><CODE>x</code>[^n]</CODE>",
        "<div><pre><code><code>x</code>[^n]</code>[^n]</pre>",
        "inline <code><code>x</code>[^n]</code>",
    ] {
        let end = if prefix.starts_with("<div>") { "</div>" } else { "" };
        let result = transform(&format!("{prefix}[^n]{end}\n\n[^n]: visible"));
        assert!(result.starts_with(&format!("{prefix}<sup")), "{result}");
        assert_eq!(result.matches("<button ").count(), 1);
    }
}

#[test]
fn tag_like_text_does_not_extend_protected_regions() {
    for tag in ["script", "style", "textarea"] {
        let prefix = format!("<div><{tag}>\"<code>\" [^n]</{tag}>");
        let result = transform(&format!("{prefix}[^n]</div>\n\n[^n]: visible"));
        assert!(result.starts_with(&format!("{prefix}<sup")), "{result}");
    }
}

#[test]
fn reports_nested_reference_at_its_original_position() {
    let report = error_report("Text[^a]\n\n[^a]: See [^b].\n\n[^b]: Nested.");
    assert_eq!(
        report,
        "error: footnote reference [^b] is not allowed inside a footnote definition\n  --> test.md:3:11\n\nerror: aborting due to 1 previous error"
    );
}

#[test]
fn reports_cyclic_and_self_references_alongside_other_errors() {
    let report = error_report("[link[^a]](url)\n\n[^a]: [^b] and [^a]\n\n[^b]: [^a]");
    assert_eq!(report.matches("inside a footnote definition").count(), 3);
    assert!(report.starts_with("error: footnote reference [^a] is not allowed inside a link"));
    assert!(report.ends_with("4 previous errors"));
}

#[test]
fn allows_literal_markers_in_definitions() {
    let output = transform(
        r"Text[^a]

[^a]: `[^b]` and \[^b] and [^missing]

[^b]: unused",
    );
    assert!(output.contains("<code>[^b]</code> and [^b] and [^missing]"));
}
