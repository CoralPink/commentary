use crate::AnyResult;

use kuchiki::NodeRef;
use minify_html::Cfg;

pub fn serialize(document: &NodeRef) -> AnyResult<String> {
    let mut bytes = Vec::new();
    document.serialize(&mut bytes)?;

    Ok(String::from_utf8(bytes)?)
}

pub fn minify(html: &str) -> Vec<u8> {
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
