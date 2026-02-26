use std::io::{self, BufRead, BufReader, Read, Write};
use std::process::{Command, Stdio};

use anyhow::{Context, Result};

use crate::colorize;
use crate::filetype::ContentType;

/// Spawn a pager (less) and pipe data to it
pub fn run(reader: Box<dyn Read>, content_type: ContentType) -> Result<()> {
    let mut args = vec!["-R"];
    if content_type == ContentType::PlainText {
        args.clear();
    }

    let mut child = Command::new("less")
        .args(&args)
        .stdin(Stdio::piped())
        .spawn()
        .context("failed to spawn less")?;

    let mut stdin = child.stdin.take().unwrap();

    let write_result = match content_type {
        ContentType::Json => {
            let colored = colorize::colorize_json(reader)?;
            write_all_ignore_broken_pipe(&mut stdin, colored.as_bytes())
        }
        ContentType::JsonLines => colorize_jsonl_ignore_broken_pipe(reader, &mut stdin),
        ContentType::PlainText => stream_plain(reader, &mut stdin),
    };

    // Ignore BrokenPipe caused by the user quitting less early
    if let Err(e) = write_result {
        if !is_broken_pipe(&e) {
            return Err(e);
        }
    }

    drop(stdin);
    child.wait().context("failed to wait for less")?;
    Ok(())
}

fn write_all_ignore_broken_pipe(writer: &mut impl Write, data: &[u8]) -> Result<()> {
    writer.write_all(data)?;
    Ok(())
}

fn colorize_jsonl_ignore_broken_pipe(reader: impl Read, writer: impl Write) -> Result<()> {
    colorize::colorize_jsonl(reader, writer)
}

fn stream_plain(reader: impl Read, mut writer: impl Write) -> Result<()> {
    let buf_reader = BufReader::new(reader);
    for line in buf_reader.lines() {
        let line = line?;
        if let Err(e) = writeln!(writer, "{}", line) {
            if e.kind() == io::ErrorKind::BrokenPipe {
                break;
            }
            return Err(e.into());
        }
    }
    Ok(())
}

fn is_broken_pipe(err: &anyhow::Error) -> bool {
    for cause in err.chain() {
        if let Some(io_err) = cause.downcast_ref::<io::Error>() {
            if io_err.kind() == io::ErrorKind::BrokenPipe {
                return true;
            }
        }
    }
    false
}
