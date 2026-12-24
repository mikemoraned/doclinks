use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use clap::Parser;
use doclinks::Docs;
use libtest_mimic::{Arguments, Failed, Trial};

/// Checks that every relative link between the markdown files under each root resolves, reporting
/// each file as a test of its own.
#[derive(Parser)]
#[command(about, long_about = None)]
struct Args {
    /// A directory whose markdown files to check. Repeat for each.
    #[arg(value_name = "ROOT", required = true)]
    roots: Vec<PathBuf>,

    /// Arguments for the test harness, such as a filter on the files' paths or `--list`.
    #[arg(last = true, value_name = "HARNESS_ARGS")]
    harness: Vec<String>,
}

fn main() -> ExitCode {
    let args = Args::parse();

    let docs = match Docs::under(&args.roots) {
        Ok(docs) => Arc::new(docs),
        Err(err) => {
            eprintln!("{err}");
            return ExitCode::FAILURE;
        }
    };
    let trials = docs
        .files()
        .iter()
        .map(|file| {
            let docs = Arc::clone(&docs);
            let file = file.clone();
            Trial::test(file.display().to_string(), move || check(&docs, &file))
        })
        .collect();

    let harness = Arguments::from_iter(std::iter::once("doclinks".to_string()).chain(args.harness));
    libtest_mimic::run(&harness, trials).exit_code()
}

fn check(docs: &Docs, file: &Path) -> Result<(), Failed> {
    let broken = docs.broken_links_in(file).map_err(|err| err.to_string())?;
    match broken.is_empty() {
        true => Ok(()),
        false => Err(broken
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
            .into()),
    }
}
