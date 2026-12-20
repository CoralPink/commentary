mod cli;
mod content;
mod dom;
mod highlight;
mod html;
mod json;
mod links;
mod pagelist;

use std::{error::Error, time::Instant};

use cli::parse_args;

const CLR_RESET: &str = "\x1b[0m";
const CLR_BC: &str = "\x1b[1;35m";
const CLR_BG: &str = "\x1b[1;32m";
const CLR_G: &str = "\x1b[32m";

const HTML_TOC: &str = "toc.html";

type AnyResult<T> = Result<T, Box<dyn Error>>;

fn measure(name: &str, process: impl FnOnce() -> AnyResult<()>) -> AnyResult<()> {
    let start = Instant::now();

    process()?;

    println!(
        "{CLR_BG}✔ {CLR_BC}{name}{CLR_RESET} Finished in {CLR_BG}{} ms{CLR_RESET}",
        start.elapsed().as_millis()
    );
    Ok(())
}

fn main() -> AnyResult<()> {
    let context = parse_args()?;

    println!(" {CLR_G}INFO{CLR_RESET} rootPath: {}", context.root_url);

    measure("content", || content::process(&context))?;
    measure("pagelist", || pagelist::process(&context))?;
    measure("json", || json::process(&context.output))?;

    Ok(())
}
