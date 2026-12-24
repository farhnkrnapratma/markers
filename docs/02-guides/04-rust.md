# Rust

```sh
cargo add markers
```

```rust
use markers::{ConversionOptions, HeadingStyle, LinkStyle};

let markdown = markers::convert("<h1>Hello</h1>");

let options = ConversionOptions::new()
    .heading_style(HeadingStyle::Setext)
    .link_style(LinkStyle::Referenced)
    .code_fence('~')
    .bullet_marker('*')
    .base_url(Some("https://example.com/".to_string()))
    .exclude_selectors(vec!["footer".to_string()])
    .include_selectors(vec!["nav".to_string()]);
let markdown = markers::convert_with_options(html, &options)?;
```

- `convert` uses the default options and cannot fail.
- `convert_with_options` returns `Result<String, String>`. The error is the message for an invalid include or exclude selector, the only thing it checks.
- The fields of `ConversionOptions` are public, so you can also build it with struct syntax over `ConversionOptions::default()`.
- `code_fence` and `bullet_marker` are `char`s and are not checked in Rust: pass `` '`' `` or `'~'`, and `'-'`, `'*'` or `'+'`. The JavaScript bindings reject anything else.

The full API is on [docs.rs](https://docs.rs/markers). The crate uses the 2024 edition (Rust 1.85 or newer). Its `napi` and `wasm` features build the JavaScript bindings and are off by default.

Conversion is synchronous; to convert many pages at once, call it from several threads. `ConversionOptions` is `Clone` and conversions share no state.
