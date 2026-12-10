use kuchiki::{NodeRef, traits::*};
use minify_html::Cfg;
use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::Instant,
};
use syntect::{
    html::{ClassStyle, ClassedHTMLGenerator},
    parsing::SyntaxSet,
    util::LinesWithEndings,
};
use url::Url;

const CLR_RESET: &str = "\x1b[0m";
const CLR_BC: &str = "\x1b[1;35m";
const CLR_BG: &str = "\x1b[1;32m";
const CLR_G: &str = "\x1b[32m";

const PATH_DIRECTORY: &str = "commentary";
const HTML_TOC: &str = "toc.html";

const URL_PRODUCTION: &str = "https://coralpink.github.io/commentary/";
const URL_LOCALHOST: &str = "http://localhost:8080/commentary/";

type AnyResult<T> = Result<T, Box<dyn Error>>;

fn main() -> AnyResult<()> {
    let args: Vec<String> = env::args().skip(1).collect();

    let mut output = PathBuf::from(PATH_DIRECTORY);
    let mut root = URL_PRODUCTION.to_owned();
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "--debug" => root = URL_LOCALHOST.to_owned(),
            "--root" => {
                i += 1;
                root = args.get(i).ok_or("--root requires a URL")?.clone();
            }
            arg if !arg.starts_with('-') => output = PathBuf::from(arg),
            arg => return Err(format!("unknown argument: {arg}").into()),
        }
        i += 1;
    }

    let root_url = Url::parse(&root)?;
    let start = Instant::now();

    println!(" {CLR_G}INFO{CLR_RESET} rootPath: {root_url}");

    process_content(&output, &root_url)?;
    println!(
        "{CLR_BG}✔ {CLR_BC}content{CLR_RESET} Finished in {CLR_BG}{} ms{CLR_RESET}",
        start.elapsed().as_millis(),
    );

    let start = Instant::now();
    process_pagelist(&output, &root_url)?;
    println!(
        "{CLR_BG}✔ {CLR_BC}pagelist{CLR_RESET} Finished in {CLR_BG}{} ms{CLR_RESET}",
        start.elapsed().as_millis()
    );

    let start = Instant::now();
    process_search_index(&output)?;
    println!(
        "{CLR_BG}✔ {CLR_BC}json{CLR_RESET} Finished in {CLR_BG}{} ms{CLR_RESET}",
        start.elapsed().as_millis()
    );
    Ok(())
}

fn process_content(root: &Path, site_url: &Url) -> AnyResult<()> {
    let mut files = Vec::new();

    collect_html(root, &mut files)?;
    let syntaxes = SyntaxSet::load_defaults_newlines();

    for path in files {
        if path.file_name().is_some_and(|name| name == HTML_TOC) {
            continue;
        }
        let input = fs::read_to_string(&path)?;
        let document = kuchiki::parse_html().one(input);

        highlight_code(&document, &syntaxes)?;

        for node in document
            .select("a[href]")
            .map_err(|_| "invalid link selector")?
        {
            let mut attrs = node.attributes.borrow_mut();
            let href = attrs.get("href").unwrap_or_default();

            if let Ok(url) = site_url.join(href)
                && url.origin() != site_url.origin()
            {
                attrs.insert("target", "_blank".to_owned());
                attrs.insert("rel", "noopener".to_owned());
            }
        }
        for node in document
            .select("video")
            .map_err(|_| "invalid video selector")?
        {
            let mut attrs = node.attributes.borrow_mut();
            attrs.insert("preload", "none".to_owned());
            attrs.insert("controls", "".to_owned());
        }
        let html = serialize(&document)?;
        fs::write(path, minify(&html))?;
    }
    Ok(())
}

fn collect_html(dir: &Path, files: &mut Vec<PathBuf>) -> AnyResult<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            collect_html(&path, files)?;
        } else if path.extension().is_some_and(|ext| ext == "html") {
            files.push(path);
        }
    }
    Ok(())
}

fn highlight_code(document: &NodeRef, syntaxes: &SyntaxSet) -> AnyResult<()> {
    let blocks: Vec<_> = document
        .select("pre code")
        .map_err(|_| "invalid code selector")?
        .collect();

    for (index, code) in blocks.into_iter().enumerate() {
        let pre = code
            .as_node()
            .parent()
            .ok_or("code element has no parent")?;

        let classes = code
            .attributes
            .borrow()
            .get("class")
            .unwrap_or_default()
            .to_owned();

        let language = classes
            .split_whitespace()
            .find_map(|c| c.strip_prefix("language-"))
            .ok_or("Code block has no language class")?;

        let source = code.text_contents();

        let syntax = match language {
            "txt" => syntaxes.find_syntax_plain_text(),
            "vim" => syntaxes.find_syntax_plain_text(), // It was supported in `highlight.js`, but it is not supported in `syntect`.
            lang => syntaxes
                .find_syntax_by_token(lang)
                .ok_or_else(|| format!("unsupported code language: {lang}"))?,
        };

        let mut html_generator = ClassedHTMLGenerator::new_with_class_style(
            syntax,
            syntaxes,
            ClassStyle::SpacedPrefixed { prefix: "syntect-" },
        );
        for line in LinesWithEndings::from(&source) {
            html_generator.parse_html_for_line_which_includes_newline(line)?;
        }
        let highlighted = html_generator.finalize();

        let fragment =
            kuchiki::parse_html().one(format!("<html><body>{highlighted}</body></html>"));
        compact_syntect_spans(&fragment)?;

        for child in code.as_node().children().collect::<Vec<_>>() {
            child.detach();
        }

        if let Ok(body) = fragment.select_first("body") {
            for child in body.as_node().children().collect::<Vec<_>>() {
                code.as_node().append(child);
            }
        }

        code.attributes
            .borrow_mut()
            .insert("translate", "no".to_owned());

        if source.chars().any(is_nerd_font_icon) {
            let mut attrs = code.attributes.borrow_mut();
            let mut class = attrs.get("class").unwrap_or_default().to_owned();
            class.push_str(" needs-nerd-font");
            attrs.insert("class", class);
        }

        let id = format!("code-{index:03}");
        let wrapper_doc = kuchiki::parse_html().one(format!(
            "<html><body><div class=\"code-block\" id=\"{id}\"></div></body></html>"
        ));
        let wrapper = wrapper_doc
            .select_first("div.code-block")
            .map_err(|_| "missing code block wrapper")?
            .as_node()
            .clone();

        pre.insert_before(wrapper.clone());
        pre.detach();

        wrapper.append(pre);

        if language != "txt" {
            let button_doc = kuchiki::parse_html().one(format!("<html><body><button type=\"button\" class=\"copy-button\" aria-label=\"Copy to Clipboard\" commandfor=\"{id}\" command=\"--copy\"><span class=\"icon-copy fa-icon\"></span><span class=\"copy-result\" role=\"status\"></span></button></body></html>"));
            let button = button_doc
                .select_first("button")
                .map_err(|_| "missing copy button")?
                .as_node()
                .clone();
            wrapper.append(button);
        }
    }
    Ok(())
}

const SYNTECT_STYLE_CLASSES: &[&str] = &[
    "syntect-keyword",
    "syntect-storage",
    "syntect-support",
    "syntect-library",
    "syntect-type",
    "syntect-constant",
    "syntect-numeric",
    "syntect-operator",
    "syntect-punctuation",
    "syntect-property",
    "syntect-property-name",
    "syntect-regexp",
    "syntect-string",
    "syntect-escape",
    "syntect-substitution",
    "syntect-interpolation",
    "syntect-symbol",
    "syntect-variable",
    "syntect-language-variable",
    "syntect-constant-variable",
    "syntect-title",
    "syntect-class",
    "syntect-function",
    "syntect-parameter",
    "syntect-comment",
    "syntect-documentation",
    "syntect-meta",
    "syntect-section",
    "syntect-tag",
    "syntect-name",
    "syntect-attribute",
    "syntect-attribute-value",
    "syntect-bullet",
    "syntect-code",
    "syntect-emphasis",
    "syntect-strong",
    "syntect-formula",
    "syntect-link",
    "syntect-quote",
    "syntect-selector-tag",
    "syntect-selector-id",
    "syntect-selector-class",
    "syntect-selector-attribute",
    "syntect-selector-pseudo",
    "syntect-template-tag",
    "syntect-template-variable",
    "syntect-inserted",
    "syntect-deleted",
];

fn compact_syntect_spans(document: &NodeRef) -> AnyResult<()> {
    let spans: Vec<_> = document
        .select("span")
        .map_err(|_| "invalid syntax span selector")?
        .collect();

    for span in &spans {
        let classes = span
            .attributes
            .borrow()
            .get("class")
            .unwrap_or_default()
            .to_owned();
        let scopes: Vec<_> = classes
            .split_whitespace()
            .filter_map(|class| class.strip_prefix("syntect-"))
            .collect();
        let style_class = syntect_style_class(&scopes);

        let mut attrs = span.attributes.borrow_mut();
        if let Some(class) = style_class {
            attrs.insert("class", class.to_owned());
        } else {
            attrs.remove("class");
        }
    }

    for span in spans.into_iter().rev() {
        let node = span.as_node();
        let class = span.attributes.borrow().get("class").map(str::to_owned);
        let parent_class = node.parent().and_then(|parent| {
            parent
                .as_element()
                .and_then(|element| element.attributes.borrow().get("class").map(str::to_owned))
        });

        if class.is_none() || class == parent_class {
            for child in node.children().collect::<Vec<_>>() {
                node.insert_before(child);
            }
            node.detach();
        }
    }

    Ok(())
}

fn syntect_style_class(scopes: &[&str]) -> Option<&'static str> {
    let mut candidates: Vec<&'static str> = scopes
        .iter()
        .filter_map(|scope| {
            SYNTECT_STYLE_CLASSES
                .iter()
                .find(|class| class.strip_prefix("syntect-") == Some(*scope))
                .copied()
        })
        .collect();

    if scopes.contains(&"variable") && scopes.contains(&"language") {
        candidates.push("syntect-language-variable");
    }
    if scopes.contains(&"variable") && scopes.contains(&"constant") {
        candidates.push("syntect-constant-variable");
    }
    if scopes.contains(&"constant") && scopes.contains(&"numeric") {
        candidates.push("syntect-numeric");
    }
    if scopes.contains(&"entity") && scopes.contains(&"name") && scopes.contains(&"class") {
        candidates.push("syntect-class");
    }
    if scopes.contains(&"entity") && scopes.contains(&"name") && scopes.contains(&"function") {
        candidates.push("syntect-function");
    }
    if scopes.contains(&"variable") && scopes.contains(&"parameter") {
        candidates.push("syntect-parameter");
    }
    if scopes.contains(&"selector") && scopes.contains(&"tag") {
        candidates.push("syntect-selector-tag");
    }
    if scopes.contains(&"selector") && scopes.contains(&"id") {
        candidates.push("syntect-selector-id");
    }
    if scopes.contains(&"selector") && scopes.contains(&"class") {
        candidates.push("syntect-selector-class");
    }
    if scopes.contains(&"selector") && scopes.contains(&"attribute") {
        candidates.push("syntect-selector-attribute");
    }
    if scopes.contains(&"selector") && scopes.contains(&"pseudo") {
        candidates.push("syntect-selector-pseudo");
    }

    SYNTECT_STYLE_CLASSES
        .iter()
        .rev()
        .find(|class| candidates.contains(class))
        .copied()
}

fn is_nerd_font_icon(c: char) -> bool {
    matches!(c as u32, 0xE000..=0xF8FF | 0xF0000..=0xFFFFD)
}

fn process_pagelist(root: &Path, site_url: &Url) -> AnyResult<()> {
    let toc = fs::read_to_string(root.join(HTML_TOC))?;
    let document = kuchiki::parse_html().one(toc);

    if let Ok(html) = document.select_first("html") {
        let mut attrs = html.attributes.borrow_mut();
        if attrs.get("lang").is_none() {
            attrs.insert("lang", "ja".to_owned());
        }
    }

    for node in document
        .select(".chapter-item.expanded")
        .map_err(|_| "invalid chapter selector")?
    {
        let mut attrs = node.attributes.borrow_mut();
        let classes: Vec<_> = attrs
            .get("class")
            .unwrap_or_default()
            .split_whitespace()
            .filter(|class| *class != "chapter-item" && *class != "expanded")
            .map(str::to_owned)
            .collect();

        if classes.is_empty() {
            attrs.remove("class");
        } else {
            attrs.insert("class", classes.join(" "));
        }
    }

    for node in document
        .select("a[target='_parent']")
        .map_err(|_| "invalid parent-link selector")?
    {
        node.attributes.borrow_mut().remove("target");
    }

    for node in document
        .select("nav[role='navigation']")
        .map_err(|_| "invalid navigation selector")?
    {
        node.attributes.borrow_mut().remove("role");
    }

    for span in document
        .select("span")
        .map_err(|_| "invalid span selector")?
        .collect::<Vec<_>>()
    {
        let node = span.as_node();
        for child in node.children().collect::<Vec<_>>() {
            node.insert_before(child);
        }
        node.detach();
    }

    for li in document
        .select("li")
        .map_err(|_| "invalid list selector")?
        .collect::<Vec<_>>()
    {
        let text = li.as_node().text_contents();
        if text.trim().is_empty()
            && !li
                .attributes
                .borrow()
                .get("class")
                .unwrap_or_default()
                .split_whitespace()
                .any(|c| c == "part-title")
        {
            li.as_node().detach();
            continue;
        }
        if li.attributes.borrow().get("class") == Some("") {
            li.attributes.borrow_mut().remove("class");
        }
    }

    for anchor in document
        .select("a[href]")
        .map_err(|_| "invalid link selector")?
    {
        let mut attrs = anchor.attributes.borrow_mut();
        if let Some(href) = attrs.get("href") {
            if let Ok(url) = site_url.join(href) {
                attrs.insert("href", url.as_str().to_owned());
            } else {
                return Err(format!("invalid href: {href}").into());
            }
        }
    }
    fs::write(root.join("pagelist.html"), minify(&serialize(&document)?))?;
    Ok(())
}

fn process_search_index(root: &Path) -> AnyResult<()> {
    let path = root.join("searchindex.js");
    let source = fs::read_to_string(&path)?;
    let marker = "window.search =";

    let assignment = source
        .split_once(marker)
        .ok_or("searchindex.js does not define window.search")?
        .1
        .trim();

    let data = if let Some(parse_call) = assignment.find("JSON.parse(") {
        let literal = assignment[parse_call + "JSON.parse(".len()..].trim_start();
        let quote = literal
            .chars()
            .next()
            .ok_or("JSON.parse has no string argument")?;
        if quote != '\'' && quote != '"' {
            return Err("JSON.parse argument is not a string literal".into());
        }
        parse_js_string_literal(literal, quote)?.0
    } else {
        assignment
            .strip_suffix(';')
            .unwrap_or(assignment)
            .trim()
            .to_owned()
    };

    let value: serde_json::Value = serde_json::from_str(&data)?;

    fs::write(root.join("searchindex.json"), serde_json::to_vec(&value)?)?;

    Ok(())
}

fn parse_js_string_literal(input: &str, quote: char) -> AnyResult<(String, &str)> {
    let mut chars = input.char_indices().peekable();

    chars.next(); // Opening quote.

    let mut output = String::new();

    while let Some((index, ch)) = chars.next() {
        if ch == quote {
            return Ok((output, &input[index + ch.len_utf8()..]));
        }
        if ch != '\\' {
            output.push(ch);
            continue;
        }

        let (_, escaped) = chars.next().ok_or("unterminated escape in search index")?;

        match escaped {
            '\\' => output.push('\\'),
            '\'' => output.push('\''),
            '"' => output.push('"'),
            'n' => output.push('\n'),
            'r' => output.push('\r'),
            't' => output.push('\t'),
            'b' => output.push('\u{0008}'),
            'f' => output.push('\u{000c}'),
            'v' => output.push('\u{000b}'),
            '0' => output.push('\0'),
            '\n' => {}
            '\r' => {
                if chars.clone().next().is_some_and(|(_, c)| c == '\n') {
                    chars.next();
                }
            }
            'x' => output.push(parse_js_hex_escape(&mut chars, 2)?),
            'u' => output.push(parse_js_hex_escape(&mut chars, 4)?),
            other => output.push(other), // JavaScript permits identity escapes in strings.
        }
    }

    Err("unterminated search index string".into())
}

fn parse_js_hex_escape(
    chars: &mut std::iter::Peekable<std::str::CharIndices<'_>>,
    digits: usize,
) -> AnyResult<char> {
    let mut value = 0u32;

    for _ in 0..digits {
        let (_, digit) = chars
            .next()
            .ok_or("incomplete hex escape in search index")?;
        value = value * 16
            + digit
                .to_digit(16)
                .ok_or("invalid hex escape in search index")?;
    }

    char::from_u32(value).ok_or_else(|| "invalid unicode escape in search index".into())
}

fn serialize(document: &NodeRef) -> AnyResult<String> {
    let mut bytes = Vec::new();
    document.serialize(&mut bytes)?;

    Ok(String::from_utf8(bytes)?)
}

fn minify(html: &str) -> Vec<u8> {
    minify_html::minify(
        html.as_bytes(),
        &Cfg {
            keep_comments: false,
            keep_closing_tags: false,
            keep_html_and_head_opening_tags: false,
            keep_input_type_text_attr: false,
            keep_ssi_comments: false,
            minify_css: true,
            minify_js: true,
            ..Cfg::default()
        },
    )
}
