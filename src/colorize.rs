use std::io::{BufRead, BufReader, Read, Write};

use anyhow::Result;
use colored_json::{ColorMode, ToColoredJson};

/// Read entire JSON input, pretty-print and syntax-highlight it
pub fn colorize_json(reader: impl Read) -> Result<String> {
    let mut buf = String::new();
    BufReader::new(reader).read_to_string(&mut buf)?;
    // Parse, pretty-print, then colorize
    let value: serde_json::Value = serde_json::from_str(&buf)?;
    let pretty = serde_json::to_string_pretty(&value)?;
    let colored = pretty.to_colored_json(ColorMode::On)?;
    Ok(colored)
}

/// Stream JSONL (one JSON per line), colorize each line, and write to writer.
/// Lines that fail to parse are passed through as-is.
pub fn colorize_jsonl(reader: impl Read, mut writer: impl Write) -> Result<()> {
    let buf_reader = BufReader::new(reader);
    for line in buf_reader.lines() {
        let line = line?;
        if line.is_empty() {
            writeln!(writer)?;
            continue;
        }
        match serde_json::from_str::<serde_json::Value>(&line) {
            Ok(value) => {
                let compact = serde_json::to_string(&value)?;
                let colored = compact.to_colored_json(ColorMode::On)?;
                writeln!(writer, "{}", colored)?;
            }
            Err(_) => {
                writeln!(writer, "{}", line)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colorize_valid_json() {
        let input = r#"{"key": "value", "num": 42}"#;
        let result = colorize_json(input.as_bytes()).unwrap();
        assert!(result.contains("key"));
        assert!(result.contains("value"));
        assert!(result.contains("42"));
        // Should contain ANSI escape codes
        assert!(result.contains("\x1b["));
    }

    #[test]
    fn colorize_invalid_json() {
        let input = b"not json";
        let result = colorize_json(input.as_slice());
        assert!(result.is_err());
    }

    #[test]
    fn colorize_jsonl_valid() {
        let input = "{\"a\":1}\n{\"b\":2}\n";
        let mut output = Vec::new();
        colorize_jsonl(input.as_bytes(), &mut output).unwrap();
        let output_str = String::from_utf8(output).unwrap();
        // Each line should contain ANSI escape codes
        assert!(output_str.contains("\x1b["));
        // Both JSON objects should be present
        assert!(output_str.contains("a"));
        assert!(output_str.contains("b"));
    }

    #[test]
    fn colorize_jsonl_with_invalid_line() {
        let input = "{\"a\":1}\nnot json\n{\"b\":2}\n";
        let mut output = Vec::new();
        colorize_jsonl(input.as_bytes(), &mut output).unwrap();
        let output_str = String::from_utf8(output).unwrap();
        // Invalid lines should be passed through as-is
        assert!(output_str.contains("not json"));
    }

    #[test]
    fn colorize_jsonl_empty_lines() {
        let input = "{\"a\":1}\n\n{\"b\":2}\n";
        let mut output = Vec::new();
        colorize_jsonl(input.as_bytes(), &mut output).unwrap();
        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("a"));
        assert!(output_str.contains("b"));
    }
}
