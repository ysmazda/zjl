use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use anyhow::{Context, Result};
use flate2::read::MultiGzDecoder;
use xz2::read::XzDecoder;

use crate::filetype::Compression;

pub fn open_reader(path: &Path, compression: Compression) -> Result<Box<dyn Read>> {
    let file =
        File::open(path).with_context(|| format!("failed to open file: {}", path.display()))?;
    let reader = BufReader::new(file);

    match compression {
        Compression::None => Ok(Box::new(reader)),
        Compression::Gzip => Ok(Box::new(MultiGzDecoder::new(reader))),
        Compression::Xz => Ok(Box::new(XzDecoder::new(reader))),
        Compression::Zstd => {
            let decoder = zstd::Decoder::new(reader)
                .with_context(|| format!("failed to initialize zstd decoder: {}", path.display()))?;
            Ok(Box::new(decoder))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn read_plain() {
        let mut f = NamedTempFile::new().unwrap();
        f.write_all(b"hello").unwrap();
        let mut reader = open_reader(f.path(), Compression::None).unwrap();
        let mut buf = String::new();
        reader.read_to_string(&mut buf).unwrap();
        assert_eq!(buf, "hello");
    }

    #[test]
    fn read_gzip() {
        let mut f = NamedTempFile::new().unwrap();
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        enc.write_all(b"gzip content").unwrap();
        let compressed = enc.finish().unwrap();
        f.write_all(&compressed).unwrap();

        let mut reader = open_reader(f.path(), Compression::Gzip).unwrap();
        let mut buf = String::new();
        reader.read_to_string(&mut buf).unwrap();
        assert_eq!(buf, "gzip content");
    }

    #[test]
    fn read_xz() {
        let mut f = NamedTempFile::new().unwrap();
        let mut enc = xz2::write::XzEncoder::new(Vec::new(), 1);
        enc.write_all(b"xz content").unwrap();
        let compressed = enc.finish().unwrap();
        f.write_all(&compressed).unwrap();

        let mut reader = open_reader(f.path(), Compression::Xz).unwrap();
        let mut buf = String::new();
        reader.read_to_string(&mut buf).unwrap();
        assert_eq!(buf, "xz content");
    }

    #[test]
    fn read_zstd() {
        let mut f = NamedTempFile::new().unwrap();
        let compressed = zstd::encode_all(b"zstd content".as_slice(), 1).unwrap();
        f.write_all(&compressed).unwrap();

        let mut reader = open_reader(f.path(), Compression::Zstd).unwrap();
        let mut buf = String::new();
        reader.read_to_string(&mut buf).unwrap();
        assert_eq!(buf, "zstd content");
    }

    #[test]
    fn read_concatenated_gzip() {
        let mut f = NamedTempFile::new().unwrap();
        // Concatenate two gzip streams
        let mut enc1 = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        enc1.write_all(b"part1").unwrap();
        let compressed1 = enc1.finish().unwrap();
        let mut enc2 = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        enc2.write_all(b"part2").unwrap();
        let compressed2 = enc2.finish().unwrap();
        f.write_all(&compressed1).unwrap();
        f.write_all(&compressed2).unwrap();

        let mut reader = open_reader(f.path(), Compression::Gzip).unwrap();
        let mut buf = String::new();
        reader.read_to_string(&mut buf).unwrap();
        assert_eq!(buf, "part1part2");
    }

    #[test]
    fn file_not_found() {
        let result = open_reader(Path::new("/nonexistent/file.txt"), Compression::None);
        assert!(result.is_err());
    }
}
