use crate::{
    AnyResult, HTML_TOC, dom,
    html::{minify, serialize},
};
use ego_tree::NodeId;
use scraper::{Html, Selector};
use std::{
    fs,
    path::{Path, PathBuf},
};
use syntect::{
    html::{ClassStyle, ClassedHTMLGenerator},
    parsing::SyntaxSet,
    util::LinesWithEndings,
};
use url::Url;

pub fn process(root: &Path, site_url: &Url) -> AnyResult<()> {
    let mut files = Vec::new();

    collect_html(root, &mut files)?;

    let syntaxes = SyntaxSet::load_defaults_newlines();

    for path in files {
        if path.file_name().is_some_and(|name| name == HTML_TOC) {
            continue;
        }
        let input = fs::read_to_string(&path)?;
        let mut document = Html::parse_document(&input);

        highlight_code(&mut document, &syntaxes)?;

        let links: Vec<_> = document
            .select(&Selector::parse("a[href]").expect("valid selector"))
            .map(|anchor| anchor.id())
            .collect();
        for id in links {
            if let Some(href) = dom::attribute(&document, id, "href")
                && let Ok(url) = site_url.join(&href)
                && url.origin() != site_url.origin()
            {
                dom::set_attribute(&mut document, id, "target", "_blank");
                dom::set_attribute(&mut document, id, "rel", "noopener");
            }
        }

        let videos: Vec<_> = document
            .select(&Selector::parse("video").expect("valid selector"))
            .map(|video| video.id())
            .collect();
        for id in videos {
            dom::set_attribute(&mut document, id, "preload", "none");
            dom::set_attribute(&mut document, id, "controls", "");
        }

        let html = serialize(&document);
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

fn highlight_code(document: &mut Html, syntaxes: &SyntaxSet) -> AnyResult<()> {
    let blocks: Vec<_> = document
        .select(&Selector::parse("pre code").expect("valid selector"))
        .map(|code| {
            let pre = code.parent().ok_or("code block has no pre element")?;
            let classes = code.value().attr("class").unwrap_or_default().to_owned();
            let language = classes
                .split_whitespace()
                .find_map(|class| class.strip_prefix("language-"))
                .ok_or("Code block has no language class")?
                .to_owned();
            Ok::<_, Box<dyn std::error::Error>>((
                code.id(),
                pre.id(),
                language,
                code.text().collect::<String>(),
            ))
        })
        .collect::<Result<_, _>>()?;

    for (index, (code_id, pre_id, language, source)) in blocks.into_iter().enumerate() {
        let syntax = match language.as_str() {
            "txt" | "vim" => syntaxes.find_syntax_plain_text(), // Vim is not supported by syntect.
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

        let mut fragment = Html::parse_fragment(&highlighted);
        compact_syntect_spans(&mut fragment)?;

        let old_children: Vec<_> = document
            .tree
            .get(code_id)
            .into_iter()
            .flat_map(|node| node.children().map(|child| child.id()).collect::<Vec<_>>())
            .collect();
        for child in old_children {
            if let Some(mut node) = document.tree.get_mut(child) {
                node.detach();
            }
        }
        dom::append_fragment(document, code_id, fragment);

        dom::set_attribute(document, code_id, "translate", "no");

        if source.chars().any(is_nerd_font_icon) {
            let mut class = dom::attribute(document, code_id, "class").unwrap_or_default();
            class.push_str(" needs-nerd-font");
            dom::set_attribute(document, code_id, "class", &class);
        }

        let id = format!("code-{index:03}");
        let wrapper = document
            .tree
            .get_mut(pre_id)
            .ok_or("missing pre element")?
            .insert_before(dom::element("div", &[("class", "code-block"), ("id", &id)]))
            .id();
        document.tree.get_mut(wrapper).unwrap().append_id(pre_id);

        if language != "txt" {
            let button = Html::parse_fragment(&format!(
                "<button type=\"button\" class=\"copy-button\" aria-label=\"Copy to Clipboard\" commandfor=\"{id}\" command=\"--copy\"><span class=\"icon-copy fa-icon\"></span><span class=\"copy-result\" role=\"status\"></span></button>"
            ));
            dom::append_fragment(document, wrapper, button);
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

fn compact_syntect_spans(document: &mut Html) -> AnyResult<()> {
    let selector = Selector::parse("span").expect("valid selector");
    let spans: Vec<NodeId> = document.select(&selector).map(|span| span.id()).collect();

    for id in &spans {
        let classes = dom::attribute(document, *id, "class").unwrap_or_default();
        let scopes: Vec<_> = classes
            .split_whitespace()
            .filter_map(|class| class.strip_prefix("syntect-"))
            .collect();
        let style_class = syntect_style_class(&scopes);

        if let Some(class) = style_class {
            dom::set_attribute(document, *id, "class", class);
        } else {
            dom::remove_attribute(document, *id, "class");
        }
    }

    for id in spans.into_iter().rev() {
        let class = dom::attribute(document, id, "class");
        let parent_id = document
            .tree
            .get(id)
            .and_then(|node| node.parent().map(|parent| parent.id()));
        let parent_class = parent_id.and_then(|parent| dom::attribute(document, parent, "class"));

        if class.is_none() || class == parent_class {
            let children: Vec<NodeId> = document
                .tree
                .get(id)
                .into_iter()
                .flat_map(|node| node.children().map(|child| child.id()).collect::<Vec<_>>())
                .collect();
            for child in children {
                if let Some(mut span) = document.tree.get_mut(id) {
                    span.insert_id_before(child);
                }
            }
            if let Some(mut span) = document.tree.get_mut(id) {
                span.detach();
            }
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
