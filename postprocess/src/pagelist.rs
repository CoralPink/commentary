use crate::{
    AnyResult, HTML_TOC,
    cli::SiteContext,
    dom,
    html::{minify, serialize},
};
use ego_tree::NodeId;
use scraper::{Html, Selector};
use std::fs;

pub fn process(site: &SiteContext) -> AnyResult<()> {
    let toc = fs::read_to_string(site.output.join(HTML_TOC))?;
    let mut document = Html::parse_document(&toc);

    let html_selector = Selector::parse("html").expect("valid selector");
    for id in document
        .select(&html_selector)
        .map(|html| html.id())
        .collect::<Vec<_>>()
    {
        if dom::attribute(&document, id, "lang").is_none() {
            dom::set_attribute(&mut document, id, "lang", "ja");
        }
    }

    let expanded = Selector::parse(".chapter-item.expanded").expect("valid selector");
    for id in document
        .select(&expanded)
        .map(|node| node.id())
        .collect::<Vec<_>>()
    {
        let classes = dom::attribute(&document, id, "class").unwrap_or_default();
        let classes: Vec<_> = classes
            .split_whitespace()
            .filter(|class| *class != "chapter-item" && *class != "expanded")
            .collect();
        if classes.is_empty() {
            dom::remove_attribute(&mut document, id, "class");
        } else {
            dom::set_attribute(&mut document, id, "class", &classes.join(" "));
        }
    }

    for selector in ["a[target='_parent']", "nav[role='navigation']"] {
        let attr = if selector.starts_with("a[") {
            "target"
        } else {
            "role"
        };
        let selector = Selector::parse(selector).expect("valid selector");
        for id in document
            .select(&selector)
            .map(|node| node.id())
            .collect::<Vec<_>>()
        {
            dom::remove_attribute(&mut document, id, attr);
        }
    }

    unwrap_elements(
        &mut document,
        &Selector::parse("span").expect("valid selector"),
    );

    let list_selector = Selector::parse("li").expect("valid selector");
    let list_items: Vec<_> = document
        .select(&list_selector)
        .map(|li| {
            (
                li.id(),
                li.text().collect::<String>(),
                li.value().attr("class").unwrap_or_default().to_owned(),
            )
        })
        .collect();
    for (id, text, class) in list_items {
        if text.trim().is_empty() && !class.split_whitespace().any(|c| c == "part-title") {
            if let Some(mut node) = document.tree.get_mut(id) {
                node.detach();
            }
        } else if class.is_empty() {
            dom::remove_attribute(&mut document, id, "class");
        }
    }

    let links = Selector::parse("a[href]").expect("valid selector");
    let links: Vec<_> = document
        .select(&links)
        .filter_map(|anchor| {
            anchor
                .value()
                .attr("href")
                .map(|href| (anchor.id(), href.to_owned()))
        })
        .collect();
    for (id, href) in links {
        let url = site
            .root_url
            .join(&href)
            .map_err(|_| format!("invalid href: {href}"))?;
        dom::set_attribute(&mut document, id, "href", url.as_str());
    }

    fs::write(
        site.output.join("pagelist.html"),
        minify(&serialize(&document)),
    )?;
    Ok(())
}

fn unwrap_elements(document: &mut Html, selector: &Selector) {
    let ids: Vec<NodeId> = document.select(selector).map(|node| node.id()).collect();
    for id in ids.into_iter().rev() {
        let children: Vec<NodeId> = document
            .tree
            .get(id)
            .into_iter()
            .flat_map(|node| node.children().map(|child| child.id()).collect::<Vec<_>>())
            .collect();
        for child in children {
            if let Some(mut node) = document.tree.get_mut(id) {
                node.insert_id_before(child);
            }
        }
        if let Some(mut node) = document.tree.get_mut(id) {
            node.detach();
        }
    }
}
