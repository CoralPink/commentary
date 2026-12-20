// Originally based on mdbook-footnote by David Drysdale.
// Modified by CoralPink for mdbook-marginalia.

use mdbook_preprocessor::{
    book::{Book, BookItem},
    errors::Error,
};

mod footnotes;

// Book::for_each_mut visits children first. Report errors in book order.
fn process_chapters(items: &mut [BookItem], report: &mut Vec<String>) {
    for item in items {
        let BookItem::Chapter(chapter) = item else { continue };

        match footnotes::transform(&chapter.content) {
            Ok(content) => chapter.content = content,
            Err(errors) => {
                let path = chapter
                    .source_path
                    .as_ref()
                    .or(chapter.path.as_ref())
                    .map(|p| p.to_string_lossy())
                    .unwrap_or_else(|| chapter.name.as_str().into());

                let mut line = 1;
                let mut line_start = 0;
                let mut cursor = 0;

                for error in errors {
                    let (range, container) = error.location();

                    for (i, _) in chapter.content[cursor..range.start].match_indices('\n') {
                        line += 1;
                        line_start = cursor + i + 1;
                    }
                    cursor = range.start;

                    let column = chapter.content[line_start..cursor].chars().count() + 1;
                    let marker = &chapter.content[range];

                    report.push(format!(
                        "error: footnote reference {marker} is not allowed inside {container}\n  --> {path}:{line}:{column}"
                    ));
                }
            }
        }

        process_chapters(&mut chapter.sub_items, report);
    }
}

pub fn replacing(mut book: Book) -> Result<Book, Error> {
    let mut report = Vec::new();

    process_chapters(&mut book.items, &mut report);

    if report.is_empty() {
        return Ok(book);
    }

    let count = report.len();
    let noun = if count == 1 { "error" } else { "errors" };

    report.push(format!("error: aborting due to {count} previous {noun}"));

    Err(Error::msg(report.join("\n\n")))
}
