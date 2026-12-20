// Originally based on mdbook-footnote by David Drysdale.
// Modified by CoralPink for mdbook-marginalia.

use mdbook_preprocessor::{
    book::{Book, BookItem},
    errors::Error,
};

mod footnotes;

pub fn replacing(mut book: Book) -> Result<Book, Error> {
    book.for_each_mut(|item| {
        if let BookItem::Chapter(chapter) = item {
            chapter.content = footnotes::transform(&chapter.content);
        }
    });

    Ok(book)
}
