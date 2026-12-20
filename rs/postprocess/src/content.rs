use std::{
    fs,
    path::{Path, PathBuf},
};

use arborium::{Config, Highlighter, HtmlFormat};
use scraper::Html;

use crate::{AnyResult, HTML_TOC, cli::SiteContext, highlight, html, links};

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

pub fn process(site: &SiteContext) -> AnyResult<()> {
    let mut files = Vec::new();

    collect_html(&site.output, &mut files)?;

    let mut highlighter = Highlighter::with_config(Config {
        html_format: HtmlFormat::ClassNamesWithPrefix("tree-sitter".to_owned()),
        ..Config::default()
    });

    for path in files {
        if path.file_name().is_some_and(|name| name == HTML_TOC) {
            continue;
        }

        let input = fs::read_to_string(&path)?;
        let mut document = Html::parse_document(&input);

        highlight::process(&mut document, &mut highlighter)?;
        links::process(&mut document, &site.root_url)?;

        let serialized = html::serialize(&document);

        fs::write(path, html::minify(&serialized))?;
    }
    Ok(())
}
