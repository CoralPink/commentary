// Originally based on mdbook-footnote by David Drysdale.
// Modified by CoralPink for mdbook-marginalia.

//! Processes Markdown footnotes, including references in raw HTML blocks.
//!
//! Collects references and definitions, renders them as HTML,
//! and applies the edits while preserving the surrounding Markdown.

use std::{collections::HashMap, fmt::Write, ops::Range};

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd, html};
use regex::regex;
use unicase::UniCase;

type Label = UniCase<String>;
type Reference = (Range<usize>, Label);
type Edit = (Range<usize>, String);

struct RenderedFootnotes {
    edits: Vec<Edit>,
    notes: String,
}

impl RenderedFootnotes {
    fn apply_to(self, source: &str) -> String {
        let Self { mut edits, notes } = self;
        edits.sort_by_key(|(range, _)| range.start);

        let mut result = String::with_capacity(source.len());
        let mut cursor = 0;

        for (range, replacement) in edits {
            result.push_str(&source[cursor..range.start]);
            result.push_str(&replacement);
            cursor = range.end;
        }

        result.push_str(&source[cursor..]);

        if !notes.is_empty() {
            result.push_str(
                notes
                    .strip_prefix('\n')
                    .filter(|_| result.ends_with('\n'))
                    .unwrap_or(&notes),
            );
        }

        result
    }
}

#[derive(Default)]
struct Footnotes {
    definitions: HashMap<Label, String>,
    refs: Vec<Reference>,
    edits: Vec<Edit>,
}

impl Footnotes {
    // HTML blocks are opaque to Markdown. Scan the entire block so quoted
    // attributes and comments can span lines.
    fn collect_html_references(&mut self, source: &str, range: Range<usize>, skip: &mut Option<String>) {
        let block = &source[range.clone()];
        let tokens =
            regex!(r#"(?is)<!--.*?(?:-->|$)|</?([a-z][\w:-]*)\b(?:[^"'<>]|"[^"]*"|'[^']*')*>|\[\^([^\[\]\r\n]+)\]"#);

        for caps in tokens.captures_iter(block) {
            let token = caps.get(0).unwrap();
            if let Some(tag) = caps.get(1) {
                let name = tag.as_str().to_ascii_lowercase();
                if token.as_str().starts_with("</") {
                    if skip.as_ref() == Some(&name) {
                        *skip = None;
                    }
                } else if skip.is_none() && matches!(name.as_str(), "pre" | "code" | "script" | "style" | "textarea") {
                    *skip = Some(name);
                }
            } else if let Some(label) = caps.get(2)
                && skip.is_none()
            {
                let escapes = block[..token.start()].bytes().rev().take_while(|&b| b == b'\\').count();
                if escapes % 2 == 0 {
                    self.refs.push((
                        range.start + token.start()..range.start + token.end(),
                        UniCase::new(label.as_str().to_owned()),
                    ));
                }
            }
        }
    }

    fn collect(source: &str) -> Self {
        let mut footnotes = Self::default();
        let mut skip = None;

        let options = Options::ENABLE_FOOTNOTES | Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
        let mut events = Parser::new_ext(source, options).into_offset_iter();

        while let Some((event, range)) = events.next() {
            match event {
                Event::Start(Tag::FootnoteDefinition(label)) => {
                    let mut body = String::new();
                    let content = events
                        .by_ref()
                        .map(|(e, _)| e)
                        .take_while(|e| *e != Event::End(TagEnd::FootnoteDefinition));
                    html::push_html(&mut body, content);
                    footnotes
                        .definitions
                        .entry(UniCase::new(label.into_string()))
                        .or_insert(body);
                    footnotes.edits.push((range, String::new()));
                }
                Event::FootnoteReference(label) if skip.is_none() => {
                    footnotes.refs.push((range, UniCase::new(label.into_string())))
                }
                Event::Start(Tag::HtmlBlock) | Event::InlineHtml(_) => {
                    footnotes.collect_html_references(source, range, &mut skip)
                }
                _ => {}
            }
        }

        footnotes
    }

    fn render(self) -> RenderedFootnotes {
        let Self {
            definitions,
            refs,
            mut edits,
        } = self;
        let mut notes = String::new();
        let mut numbers = HashMap::new();

        for (range, label) in refs {
            let Some(body) = definitions.get(&label) else { continue };
            let next = numbers.len() + 1;
            let (number, count) = numbers.entry(label).or_insert((next, 0));

            *count += 1;

            let suffix = if *count == 1 {
                write!(notes, "\n\n<aside class=\"ft-definition\" role=\"doc-footnote\" id=\"ft-{number}\">\n<sup><a href=\"#to-ft-{number}\">{number}:</a></sup>{body}</aside>").unwrap();
                String::new()
            } else {
                format!("-{count}")
            };

            edits.push((range, format!(r##"<sup class="ft-reference"><button type="button" id="to-ft-{number}{suffix}" data-href="#ft-{number}" aria-expanded="false">{number}</button></sup>"##)));
        }

        RenderedFootnotes { edits, notes }
    }
}

pub(super) fn transform(source: &str) -> String {
    if !source.contains("[^") {
        return source.to_owned();
    }

    Footnotes::collect(source).render().apply_to(source)
}
