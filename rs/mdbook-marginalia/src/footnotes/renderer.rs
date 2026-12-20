use std::{collections::HashMap, fmt::Write};

use super::{Edit, Footnotes, scanner::Reference};

pub(super) struct RenderedFootnotes {
    edits: Vec<Edit>,
    notes: String,
}

impl RenderedFootnotes {
    pub(super) fn apply_to(self, source: &str) -> String {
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

fn write_definition(notes: &mut String, number: usize, body: &str) {
    write!(
        notes,
        r##"

<aside class="ft-definition" role="doc-footnote" id="ft-{number}">
<sup><a href="#to-ft-{number}">{number}:</a></sup>{body}</aside>"##
    )
    .unwrap();
}

fn build_reference(number: usize, suffix: &str) -> String {
    format!(
        r##"<sup class="ft-reference"><button type="button" id="to-ft-{number}{suffix}" data-href="#ft-{number}" aria-expanded="false">{number}</button></sup>"##
    )
}

impl Footnotes {
    pub(super) fn render(self) -> RenderedFootnotes {
        let Self {
            definitions,
            refs,
            mut edits,
        } = self;

        let mut notes = String::new();
        let mut numbers = HashMap::new();

        for Reference { range, label, .. } in refs {
            let Some(body) = definitions.get(&label) else { continue };
            let next = numbers.len() + 1;
            let (number, count) = numbers.entry(label).or_insert((next, 0));

            *count += 1;

            let suffix = if *count == 1 {
                write_definition(&mut notes, *number, body);
                String::new()
            } else {
                format!("-{count}")
            };

            edits.push((range, build_reference(*number, &suffix)));
        }

        RenderedFootnotes { edits, notes }
    }
}
