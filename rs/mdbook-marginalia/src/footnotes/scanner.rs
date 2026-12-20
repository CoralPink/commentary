use std::{collections::HashMap, ops::Range};

use pulldown_cmark::{Event, Parser, Tag};
use regex::regex;
use unicase::UniCase;

use super::{FootnoteError, Label, OPTIONS};

pub(super) struct Reference {
    pub(super) range: Range<usize>,
    pub(super) label: Label,
    in_anchor: bool,
}

#[derive(Default)]
pub(super) struct Scanner {
    protected_tags: Vec<String>,
    in_anchor: bool,
    refs: Vec<Reference>,
}

impl Scanner {
    // HTML blocks are opaque to Markdown. Scan the entire block so quoted
    // attributes and comments can span lines.
    fn collect_html_references(&mut self, source: &str, range: Range<usize>) {
        let block = &source[range.clone()];
        let tokens =
            regex!(r#"(?is)<!--.*?(?:-->|$)|</?([a-z][\w:-]*)\b(?:[^"'<>]|"[^"]*"|'[^']*')*>|\[\^([^\[\]\r\n]+)\]"#);

        for caps in tokens.captures_iter(block) {
            let token = caps.get(0).unwrap();

            if let Some(tag) = caps.get(1) {
                let name = tag.as_str().to_ascii_lowercase();
                let closing = token.as_str().starts_with("</");

                if closing && self.protected_tags.last() == Some(&name) {
                    self.protected_tags.pop();
                    continue;
                }

                // Inside these elements only the matching end tag is markup.
                if matches!(
                    self.protected_tags.last().map(String::as_str),
                    Some("script" | "style" | "textarea")
                ) {
                    continue;
                }

                if self.protected_tags.is_empty() && name == "a" {
                    self.in_anchor = !closing;
                } else if !closing && matches!(name.as_str(), "pre" | "code" | "script" | "style" | "textarea") {
                    self.protected_tags.push(name);
                }
            } else if let Some(label) = caps.get(2)
                && self.protected_tags.is_empty()
            {
                let escapes = block[..token.start()].bytes().rev().take_while(|&b| b == b'\\').count();

                if escapes % 2 == 0 {
                    self.refs.push(Reference {
                        range: range.start + token.start()..range.start + token.end(),
                        label: UniCase::new(label.as_str().to_owned()),
                        in_anchor: self.in_anchor,
                    });
                }
            }
        }
    }

    pub(super) fn scan(&mut self, source: &str, event: &Event<'_>, range: &Range<usize>) {
        match event {
            Event::FootnoteReference(label) if self.protected_tags.is_empty() => self.refs.push(Reference {
                range: range.clone(),
                label: UniCase::new(label.to_string()),
                in_anchor: self.in_anchor,
            }),
            Event::Start(Tag::HtmlBlock) | Event::InlineHtml(_) => self.collect_html_references(source, range.clone()),
            _ => {}
        }
    }

    fn validate(&self, source: &str) -> Result<(), Vec<FootnoteError>> {
        if self.refs.is_empty() {
            return Ok(());
        }

        // A footnote clears pulldown-cmark's pending link stack. Mask references
        // without shifting byte offsets so the outer links and images parse normally.
        let mut masked = source.to_owned();

        for reference in &self.refs {
            masked.replace_range(reference.range.clone(), &"x".repeat(reference.range.len()));
        }

        let mut errors = Vec::new();
        let mut events = Parser::new_ext(&masked, OPTIONS).into_offset_iter().peekable();
        let mut definition_end = 0;
        let mut link_end = 0;
        let mut image_end = 0;

        for reference in &self.refs {
            let offset = reference.range.start;

            while let Some((event, range)) = events.next_if(|(_, range)| range.start <= offset) {
                match event {
                    Event::Start(Tag::Link { .. }) => link_end = link_end.max(range.end),
                    Event::Start(Tag::Image { .. }) => image_end = image_end.max(range.end),
                    Event::Start(Tag::FootnoteDefinition(_)) => definition_end = range.end,
                    _ => {}
                }
            }
            if offset < image_end {
                errors.push(FootnoteError::InsideImage(reference.range.clone()));
            } else if reference.in_anchor || offset < link_end {
                errors.push(FootnoteError::InsideLink(reference.range.clone()));
            } else if offset < definition_end {
                errors.push(FootnoteError::NestedReference(reference.range.clone()));
            }
        }

        if errors.is_empty() { Ok(()) } else { Err(errors) }
    }

    pub(super) fn finish(
        mut self,
        source: &str,
        definitions: &HashMap<Label, String>,
    ) -> Result<Vec<Reference>, Vec<FootnoteError>> {
        self.refs.retain(|r| definitions.contains_key(&r.label));
        self.validate(source)?;

        Ok(self.refs)
    }
}
