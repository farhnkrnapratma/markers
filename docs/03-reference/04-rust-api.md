# Rust API

The public items of the `markers` crate. The full rustdoc is on [docs.rs/markers](https://docs.rs/markers).

## Prerequisites

- Rust 1.85 or newer, and the crate added with `cargo add markers@0.1.0-alpha.1` ([Installation](../01-getting-started/01-installation.md#rust)).

## Functions

| Item | Returns | Description |
| --- | --- | --- |
| `convert(html: &str)` | `String` | Converts with the default options. Cannot fail |
| `convert_with_options(html: &str, options: &ConversionOptions)` | `Result<String, String>` | Converts with options. `Err` holds the message for an invalid selector or `base_url` |

## `ConversionOptions`

`Default`, `Clone`, `Debug`. Every field is public and has a builder method of the same name on `ConversionOptions::new()`.

| Field | Type | Default | Description |
| --- | --- | --- | --- |
| `heading_style` | `HeadingStyle` | `Atx` | [`headingStyle`](02-options.md#headingstyle) |
| `link_style` | `LinkStyle` | `Inline` | [`linkStyle`](02-options.md#linkstyle) |
| `code_fence` | `char` | `` '`' `` | [`codeFence`](02-options.md#codefence); not checked in Rust |
| `bullet_marker` | `char` | `'-'` | [`bulletMarker`](02-options.md#bulletmarker); not checked in Rust |
| `base_url` | `Option<String>` | `None` | [`baseUrl`](02-options.md#baseurl) |
| `exclude_selectors` | `Vec<String>` | empty | [`excludeSelectors`](02-options.md#excludeselectors) |
| `include_selectors` | `Vec<String>` | empty | [`includeSelectors`](02-options.md#includeselectors) |

## Enums

| Enum | Variants |
| --- | --- |
| `HeadingStyle` | `Atx` (default), `Setext` |
| `LinkStyle` | `Inline` (default), `Referenced` |

## Crate features

| Feature | Default | Builds |
| --- | --- | --- |
| `napi` | off | The Node.js addon |
| `wasm` | off | The WebAssembly bindings |

Edition 2024, Rust 1.85 or newer.

## See also

- [Use the Rust crate](../02-guides/06-use-the-rust-crate.md)

---

← [HTML elements](03-html-elements.md) · [Index](../README.md) · [Errors and limits](05-errors-and-limits.md) →
