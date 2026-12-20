use scraper::{Html, Selector};
use url::Url;

use crate::{AnyResult, dom};

pub fn process(document: &mut Html, site_url: &Url) -> AnyResult<()> {
    let links: Vec<_> = document
        .select(&Selector::parse("a[href]").expect("valid selector"))
        .map(|anchor| anchor.id())
        .collect();

    for id in links {
        if let Some(href) = dom::attribute(document, id, "href")
            && let Ok(url) = site_url.join(&href)
            && url.origin() != site_url.origin()
        {
            dom::set_attribute(document, id, "target", "_blank");
            dom::set_attribute(document, id, "rel", "noopener");
        }
    }

    let videos: Vec<_> = document
        .select(&Selector::parse("video").expect("valid selector"))
        .map(|video| video.id())
        .collect();

    for id in videos {
        dom::set_attribute(document, id, "preload", "none");
        dom::set_attribute(document, id, "controls", "");
    }

    Ok(())
}
