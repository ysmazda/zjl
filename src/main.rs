mod colorize;
mod decompress;
mod filetype;
mod pager;

use std::io::{self, Read};
use std::path::PathBuf;
use std::process;

use anyhow::{bail, Result};
use clap::Parser;

use filetype::ContentType;

#[derive(Parser)]
#[command(name = "zjl", about = "zcat + jq + less: decompress, pretty-print, and page compressed JSON files")]
struct Cli {
    /// File path to display (reads from stdin if omitted)
    file: Option<PathBuf>,

    /// Colorize stdin input as JSON
    #[arg(long, conflicts_with = "jsonl")]
    json: bool,

    /// Colorize stdin input as JSONL (one JSON per line)
    #[arg(long, conflicts_with = "json")]
    jsonl: bool,
}

fn run() -> Result<()> {
    let cli = Cli::parse();

    match cli.file {
        Some(ref path) => {
            if !path.exists() {
                bail!("file not found: {}", path.display());
            }
            let ft = filetype::classify(path);
            let reader = decompress::open_reader(path, ft.compression)?;
            pager::run(reader, ft.content_type)?;
        }
        None => {
            let content_type = if cli.json {
                ContentType::Json
            } else if cli.jsonl {
                ContentType::JsonLines
            } else {
                ContentType::PlainText
            };
            let reader: Box<dyn Read> = Box::new(io::stdin().lock());
            pager::run(reader, content_type)?;
        }
    }

    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("zjl: {:#}", e);
        process::exit(1);
    }
}
