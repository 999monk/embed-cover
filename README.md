# embedcover

Simple CLI tool to embed cover art into audio files.

## Install

```bash
cargo install embed-cover
```

## Usage

```bash
embed-cover             # Current directory
embed-cover /path/to    # Specific folder
embed-cover --auto      # Auto-select cover (no prompt)
embed-cover --force     # Replace existing covers
embed-cover --dry-run   # Preview only
```

## Options

| Flag | Description |
|------|-------------|
| `-a, --auto` | Auto-select largest cover (no prompt) |
| `-f, --force` | Replace existing covers |
| `--dry-run` | Preview what would be done |

## Supported Formats

**Audio:** mp3, flac, m4a, mp4, ogg, opus, wma  
**Images:** jpg, jpeg, png

## How it works

1. Scans folder for cover images (cover.jpg, folder.png, etc.)
2. Finds audio files in the same folder
3. Embeds the largest/selected cover into each audio file
4. Skips files that already have cover (use --force to replace)

## License

MIT
