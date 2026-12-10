mod content;
mod dom;
mod html;
mod json;
mod pagelist;

use std::{env, error::Error, path::PathBuf, time::Instant};
use url::Url;

const CLR_RESET: &str = "\x1b[0m";
const CLR_BC: &str = "\x1b[1;35m";
const CLR_BG: &str = "\x1b[1;32m";
const CLR_G: &str = "\x1b[32m";

const PATH_DIRECTORY: &str = "commentary";
pub(crate) const HTML_TOC: &str = "toc.html";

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
    println!(" {CLR_G}INFO{CLR_RESET} rootPath: {root_url}");

    let start = Instant::now();

    content::process(&output, &root_url)?;
    println!(
        "{CLR_BG}✔ {CLR_BC}content{CLR_RESET} Finished in {CLR_BG}{} ms{CLR_RESET}",
        start.elapsed().as_millis(),
    );

    let start = Instant::now();

    pagelist::process(&output, &root_url)?;
    println!(
        "{CLR_BG}✔ {CLR_BC}pagelist{CLR_RESET} Finished in {CLR_BG}{} ms{CLR_RESET}",
        start.elapsed().as_millis()
    );

    let start = Instant::now();

    json::process(&output)?;
    println!(
        "{CLR_BG}✔ {CLR_BC}json{CLR_RESET} Finished in {CLR_BG}{} ms{CLR_RESET}",
        start.elapsed().as_millis()
    );

    Ok(())
}
