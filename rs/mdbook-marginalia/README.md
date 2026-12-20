# mdbook-marginalia

_A little more than footnotes. 🪶_

An [mdBook](https://github.com/rust-lang/mdBook) preprocessor that displays marginalia in popups and at the end of each chapter.

> [!NOTE]
> Popup functionality requires additional JavaScript and CSS
> provided by the Commentary theme.

## Usage

Install with `cargo install --path rs/mdbook-marginalia --locked` from the book root.
When using mdbook-admonish, run it before this preprocessor.

```toml
[preprocessor.marginalia]
after = ["admonish"]
```

Use Markdown note references in prose or HTML text. Put definitions outside raw HTML blocks, separated from them by a blank line.

```markdown
<div class="example">
First mention[^note]
</div>

Another mention[^note].

[^note]: A **formatted** note.

    A second paragraph.
```

Numbers follow the first reference in each chapter. Repeated references share a definition, whose backlink targets the first mention.
Unreferenced definitions are omitted. The old `{{footnote: ...}}` syntax is no longer expanded.

## Invalid references

Place references after links and images, as in `[text](url)[^note]` or `![alt](image.png)[^note]`.
A reference inside a Markdown link, image description, or HTML anchor would put a button inside a link or image.
Footnote definitions cannot reference other footnotes or themselves.
To show a literal marker, use inline code or escape the opening bracket (`\[^note]`).

Marginalia reports all such references with matching definitions across the book and stops the build.

Line and column numbers start at 1 and refer to the Markdown received from earlier preprocessors.
For example, expanding an admonition can shift line numbers.
Columns count Unicode characters, not bytes.

## Acknowledgements

mdbook-marginalia was originally based on [mdbook-footnote](https://github.com/daviddrysdale/mdbook-footnote) by David Drysdale, and has since been substantially rewritten.

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
See [NOTICE](NOTICE) for attribution and modification details.
