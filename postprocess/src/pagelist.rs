use crate::{
    AnyResult, HTML_TOC,
    html::{minify, serialize},
};

use kuchiki::traits::*;
use std::{fs, path::Path};
use url::Url;

pub fn process(root: &Path, site_url: &Url) -> AnyResult<()> {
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
