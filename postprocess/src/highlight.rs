use crate::{AnyResult, dom};

use arborium::Highlighter;
use scraper::{Html, Selector};

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn is_nerd_font_icon(c: char) -> bool {
    matches!(c as u32, 0xE000..=0xF8FF | 0xF0000..=0xFFFFD)
}

pub fn process(document: &mut Html, highlighter: &mut Highlighter) -> AnyResult<()> {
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
        let trailing_newlines = source
            .chars()
            .rev()
            .take_while(|character| *character == '\n')
            .count();

        let language = match language.as_str() {
            "txt" => None,
            "sh" | "shell" => Some("bash"),
            "vimscript" => Some("vim"),
            other => Some(other),
        };

        let highlighted = language
            .map(|language| {
                highlighter
                    .highlight(language, &source)
                    .map_err(|error| format!("failed to highlight {language}: {error}"))
            })
            .transpose()?;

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

        if let Some(highlighted) = highlighted {
            let highlighted = format!("{highlighted}{}", "\n".repeat(trailing_newlines));
            let fragment = Html::parse_fragment(&highlighted);
            dom::append_fragment(document, code_id, fragment);
        } else {
            let text = Html::parse_fragment(&escape_html(&source));
            dom::append_fragment(document, code_id, text);
        }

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

        if language.is_some() {
            let button = Html::parse_fragment(&format!(
                "<button type=\"button\" class=\"copy-button\" aria-label=\"Copy to Clipboard\" commandfor=\"{id}\" command=\"--copy\"><span class=\"icon-copy fa-icon\"></span><span class=\"copy-result\" role=\"status\"></span></button>"
            ));
            dom::append_fragment(document, wrapper, button);
        }
    }
    Ok(())
}
