use std::{env, path::PathBuf};

use url::Url;

use crate::AnyResult;

const URL_PRODUCTION: &str = "https://coralpink.github.io";
const URL_LOCALHOST: &str = "http://localhost:8080";

const PATH_DIRECTORY: &str = "commentary";

pub struct SiteContext {
    pub output: PathBuf,
    pub root_url: Url,
}

pub fn parse_args() -> AnyResult<SiteContext> {
    let args: Vec<String> = env::args().skip(1).collect();

    let mut output = PathBuf::from(PATH_DIRECTORY);
    let mut root = format!("{URL_PRODUCTION}/{PATH_DIRECTORY}/");
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "--debug" => {
                root = format!("{URL_LOCALHOST}/{PATH_DIRECTORY}/");
            }
            "--root" => {
                i += 1;
                root = args.get(i).ok_or("--root requires a URL")?.clone();
            }
            arg if !arg.starts_with('-') => {
                output = PathBuf::from(arg);
            }
            arg => return Err(format!("unknown argument: {arg}").into()),
        }
        i += 1;
    }

    Ok(SiteContext {
        output,
        root_url: Url::parse(&root)?,
    })
}
