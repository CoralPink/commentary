// Originally based on mdbook-footnote by David Drysdale.
// Modified by CoralPink for mdbook-marginalia.

//! Processes Markdown footnotes, including references in raw HTML blocks.
//!
//! Collects references and definitions, renders them as HTML,
//! and applies the edits while preserving the surrounding Markdown.

use std::{collections::HashMap, ops::Range};

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd, html};
use unicase::UniCase;

use self::scanner::{Reference, Scanner};

mod renderer;
mod scanner;

type Label = UniCase<String>;
type Edit = (Range<usize>, String);

const OPTIONS: Options = Options::ENABLE_FOOTNOTES
    .union(Options::ENABLE_TABLES)
    .union(Options::ENABLE_STRIKETHROUGH);

#[derive(Debug)]
pub(super) enum FootnoteError {
    InsideLink(Range<usize>),
    InsideImage(Range<usize>),
}

impl FootnoteError {
    pub(super) fn location(self) -> (Range<usize>, &'static str) {
        match self {
            Self::InsideLink(offset) => (offset, "a link"),
            Self::InsideImage(offset) => (offset, "an image"),
        }
    }
}

#[derive(Default)]
struct Footnotes {
    definitions: HashMap<Label, String>,
    refs: Vec<Reference>,
    edits: Vec<Edit>,
}

impl Footnotes {
    fn collect(source: &str) -> Result<Self, Vec<FootnoteError>> {
        let mut footnotes = Self::default();
        let mut scanner = Scanner::default();
        let mut events = Parser::new_ext(source, OPTIONS).into_offset_iter();

        while let Some((event, range)) = events.next() {
            if let Event::Start(Tag::FootnoteDefinition(label)) = event {
                let mut body = String::new();
                let content = events
                    .by_ref()
                    .take_while(|(e, _)| *e != Event::End(TagEnd::FootnoteDefinition))
                    .map(|(e, range)| {
                        scanner.scan(source, &e, &range);
                        e
                    });
                html::push_html(&mut body, content);
                footnotes
                    .definitions
                    .entry(UniCase::new(label.into_string()))
                    .or_insert(body);
                footnotes.edits.push((range, String::new()));
            } else {
                scanner.scan(source, &event, &range);
            }
        }
        footnotes.refs = scanner.finish(source, &footnotes.definitions)?;

        // Definition bodies are already rendered. Only edit references in chapter text.
        let mut definitions = footnotes.edits.iter().peekable();

        footnotes.refs.retain(|r| {
            while definitions.next_if(|(range, _)| range.end <= r.range.start).is_some() {}
            !definitions
                .peek()
                .is_some_and(|(range, _)| range.contains(&r.range.start))
        });

        Ok(footnotes)
    }
}

pub(super) fn transform(source: &str) -> Result<String, Vec<FootnoteError>> {
    if !source.contains("[^") {
        return Ok(source.to_owned());
    }

    Ok(Footnotes::collect(source)?.render().apply_to(source))
}
