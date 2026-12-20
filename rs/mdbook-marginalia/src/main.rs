use std::{io, process};

use clap::{Arg, ArgMatches, Command};
use mdbook_preprocessor::{Preprocessor, PreprocessorContext, book::Book, errors::Result};
use semver::{Version, VersionReq};

use crate::marginalia_lib::Marginalia;

mod marginalia_lib {
    use super::*;

    pub struct Marginalia;

    impl Marginalia {
        pub fn new() -> Marginalia {
            Marginalia
        }
    }

    impl Preprocessor for Marginalia {
        fn name(&self) -> &str {
            "marginalia-preprocessor"
        }

        fn run(&self, _ctx: &PreprocessorContext, book: Book) -> Result<Book> {
            mdbook_marginalia::replacing(book)
        }

        fn supports_renderer(&self, renderer: &str) -> Result<bool> {
            Ok(renderer != "not-supported")
        }
    }
}

pub fn make_app() -> Command {
    Command::new("marginalia-preprocessor")
        .about("An mdBook preprocessor that renders marginalia from Markdown notes")
        .subcommand(
            Command::new("supports")
                .arg(Arg::new("renderer").required(true))
                .about("Check whether a renderer is supported by this preprocessor"),
        )
}

fn handle_supports(pre: &dyn Preprocessor, sub_args: &ArgMatches) -> ! {
    let renderer = sub_args.get_one::<String>("renderer").expect("Required argument");

    // Signal whether the renderer is supported by exiting with 1 or 0.
    if pre.supports_renderer(renderer).unwrap_or(false) {
        process::exit(0);
    } else {
        process::exit(1);
    }
}

fn handle_preprocessing(pre: &dyn Preprocessor) -> Result<()> {
    let (ctx, book) = mdbook_preprocessor::parse_input(io::stdin())?;

    let book_version = Version::parse(&ctx.mdbook_version)?;
    let version_req = VersionReq::parse(mdbook_preprocessor::MDBOOK_VERSION)?;

    if !version_req.matches(&book_version) {
        eprintln!(
            "Warning: The {} plugin was built against version {} of mdbook, but we're being called from version {}",
            pre.name(),
            mdbook_preprocessor::MDBOOK_VERSION,
            ctx.mdbook_version
        );
    }

    let processed_book = pre.run(&ctx, book)?;
    serde_json::to_writer(io::stdout(), &processed_book)?;

    Ok(())
}

fn main() {
    let matches = make_app().get_matches();
    let preprocessor = Marginalia::new();

    if let Some(sub_args) = matches.subcommand_matches("supports") {
        handle_supports(&preprocessor, sub_args);
    } else if let Err(e) = handle_preprocessing(&preprocessor) {
        eprintln!("{e}");
        process::exit(1);
    }
}
