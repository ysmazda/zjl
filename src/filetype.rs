use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compression {
    None,
    Gzip,
    Xz,
    Zstd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentType {
    Json,
    JsonLines,
    PlainText,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileType {
    pub compression: Compression,
    pub content_type: ContentType,
}

pub fn classify(path: &Path) -> FileType {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_lowercase();

    let (compression, remaining) = strip_compression_ext(&name);
    let content_type = detect_content_type(remaining);

    FileType {
        compression,
        content_type,
    }
}

fn strip_compression_ext(name: &str) -> (Compression, &str) {
    if let Some(stem) = name.strip_suffix(".gz") {
        (Compression::Gzip, stem)
    } else if let Some(stem) = name.strip_suffix(".xz") {
        (Compression::Xz, stem)
    } else if let Some(stem) = name.strip_suffix(".zst") {
        (Compression::Zstd, stem)
    } else {
        (Compression::None, name)
    }
}

fn detect_content_type(name: &str) -> ContentType {
    if name.ends_with(".json") {
        ContentType::Json
    } else if name.ends_with(".jsonl") || name.ends_with(".ndjson") {
        ContentType::JsonLines
    } else {
        ContentType::PlainText
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn ft(s: &str) -> FileType {
        classify(&PathBuf::from(s))
    }

    #[test]
    fn plain_text() {
        assert_eq!(
            ft("a.txt"),
            FileType {
                compression: Compression::None,
                content_type: ContentType::PlainText,
            }
        );
    }

    #[test]
    fn plain_text_gz() {
        assert_eq!(
            ft("a.txt.gz"),
            FileType {
                compression: Compression::Gzip,
                content_type: ContentType::PlainText,
            }
        );
    }

    #[test]
    fn plain_text_xz() {
        assert_eq!(
            ft("a.log.xz"),
            FileType {
                compression: Compression::Xz,
                content_type: ContentType::PlainText,
            }
        );
    }

    #[test]
    fn plain_text_zst() {
        assert_eq!(
            ft("a.csv.zst"),
            FileType {
                compression: Compression::Zstd,
                content_type: ContentType::PlainText,
            }
        );
    }

    #[test]
    fn json() {
        assert_eq!(
            ft("data.json"),
            FileType {
                compression: Compression::None,
                content_type: ContentType::Json,
            }
        );
    }

    #[test]
    fn json_gz() {
        assert_eq!(
            ft("data.json.gz"),
            FileType {
                compression: Compression::Gzip,
                content_type: ContentType::Json,
            }
        );
    }

    #[test]
    fn json_xz() {
        assert_eq!(
            ft("data.json.xz"),
            FileType {
                compression: Compression::Xz,
                content_type: ContentType::Json,
            }
        );
    }

    #[test]
    fn json_zst() {
        assert_eq!(
            ft("data.json.zst"),
            FileType {
                compression: Compression::Zstd,
                content_type: ContentType::Json,
            }
        );
    }

    #[test]
    fn jsonl() {
        assert_eq!(
            ft("events.jsonl"),
            FileType {
                compression: Compression::None,
                content_type: ContentType::JsonLines,
            }
        );
    }

    #[test]
    fn jsonl_gz() {
        assert_eq!(
            ft("events.jsonl.gz"),
            FileType {
                compression: Compression::Gzip,
                content_type: ContentType::JsonLines,
            }
        );
    }

    #[test]
    fn ndjson() {
        assert_eq!(
            ft("stream.ndjson"),
            FileType {
                compression: Compression::None,
                content_type: ContentType::JsonLines,
            }
        );
    }

    #[test]
    fn ndjson_zst() {
        assert_eq!(
            ft("stream.ndjson.zst"),
            FileType {
                compression: Compression::Zstd,
                content_type: ContentType::JsonLines,
            }
        );
    }

    #[test]
    fn no_extension() {
        assert_eq!(
            ft("Makefile"),
            FileType {
                compression: Compression::None,
                content_type: ContentType::PlainText,
            }
        );
    }

    #[test]
    fn case_insensitive() {
        assert_eq!(
            ft("Data.JSON.GZ"),
            FileType {
                compression: Compression::Gzip,
                content_type: ContentType::Json,
            }
        );
    }
}
