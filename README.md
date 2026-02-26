# zjl: zcat + jq + less

A CLI tool that decompresses, pretty-prints, and pages compressed JSON/JSONL/text files in a single command.

No more typing `zcat foo.json.gz | jq . | less` every time.

## Installation

```bash
cargo install --path .
```

## Usage

```bash
zjl <file>
```

File extensions are used to automatically detect the compression format and content type, then the appropriate pipeline is executed.

### Examples

```bash
zjl data.json           # colorize JSON → less -R
zjl data.json.gz        # gunzip → colorize JSON → less -R
zjl events.jsonl.zst    # zstd decompress → colorize each line → less -R
zjl access.log.xz       # xz decompress → less
zjl README.txt          # less
```

### Reading from stdin

```bash
curl -s https://example.com/api | zjl --json
cat events.jsonl | zjl --jsonl
```

| Flag | Description |
|---|---|
| `--json` | Colorize stdin as JSON |
| `--jsonl` | Colorize stdin as JSONL (one JSON per line) |

## File type detection rules

| File | Pipeline |
|---|---|
| `a.txt` | less |
| `a.txt.gz` / `.xz` / `.zst` | decompress → less |
| `a.json` | colorize JSON → less -R |
| `a.json.gz` / `.xz` / `.zst` | decompress → colorize JSON → less -R |
| `a.jsonl` / `a.ndjson` | colorize each line → less -R |
| `a.jsonl.gz` / `.xz` / `.zst` | decompress → colorize each line → less -R |

## Supported compression formats

| Extension | Format |
|---|---|
| `.gz` | gzip (supports concatenated streams) |
| `.xz` | xz |
| `.zst` | Zstandard |

## License

MIT
