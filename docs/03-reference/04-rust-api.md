# Rust API

The full reference is on [docs.rs](https://docs.rs/markers).

| Item | Is |
| --- | --- |
| `convert(html: &str) -> String` | Converts with the default options |
| `convert_with_options(html: &str, options: &ConversionOptions) -> Result<String, String>` | Converts with options; `Err` holds the message for an invalid selector |
| `ConversionOptions` | `heading_style`, `link_style`, `code_fence: char`, `bullet_marker: char`, `base_url: Option<String>`, `exclude_selectors: Vec<String>`, `include_selectors: Vec<String>`; `Default`, `Clone`, and a builder method per field from `ConversionOptions::new()` |
| `HeadingStyle` | `Atx` (default), `Setext` |
| `LinkStyle` | `Inline` (default), `Referenced` |

See [Rust](../02-guides/04-rust.md) for an example, and [Options](02-options.md) for what each field does.
