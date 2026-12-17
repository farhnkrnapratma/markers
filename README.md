# markers

[![CircleCI](https://dl.circleci.com/status-badge/img/circleci/stZqvYiNAK17m5zy7ERCb/5KDDkHQnUroSHKP957pxaW/tree/main.svg?style=svg)](https://dl.circleci.com/status-badge/redirect/circleci/stZqvYiNAK17m5zy7ERCb/5KDDkHQnUroSHKP957pxaW/tree/main) [![codecov](https://codecov.io/gh/farhnkrnapratma/markers/graph/badge.svg)](https://codecov.io/gh/farhnkrnapratma/markers) [![npm](https://img.shields.io/npm/v/@farhnkrnapratma/markers?label=npm)](https://www.npmjs.com/package/@farhnkrnapratma/markers) [![crates.io](https://img.shields.io/crates/v/markers?label=crates.io)](https://crates.io/crates/markers) [![docs.rs](https://img.shields.io/docsrs/markers)](https://docs.rs/markers) [![Conventional Commits](https://img.shields.io/badge/Conventional_Commits-1.0.0-fe5196?logo=conventionalcommits&logoColor=white)](https://www.conventionalcommits.org) [![Built with Nix](https://img.shields.io/badge/built_with-Nix-5277C3?logo=nixos&logoColor=white)](https://nixos.org) ![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)

Converts HTML to clean GitHub Flavored Markdown. It is built for turning web pages into text for large language models: page chrome and non-text elements are dropped, unsafe links are removed, and CSS selectors let you keep only the content you want. The converter is written in Rust and is available as a Rust crate, as an npm package for Node.js and Bun, and as WebAssembly for browsers.

> **Alpha.** The API may still change before 1.0.0.

## Features

- **GitHub Flavored Markdown output**: headings, lists, task lists, tables, blockquotes, code blocks, strikethrough, links and images, plus definition lists, `<details>`, figures and abbreviations.
- **Clean text for LLMs**: `<head>`, `<script>`, `<style>`, `<noscript>`, `<template>`, `<nav>`, `<svg>`, `<iframe>`, `<object>`, `<canvas>` and `<select>` are dropped, and `javascript:` links are removed while their text is kept.
- **Selectors**: drop more of a page with CSS selectors, and keep the parts you name even inside dropped ones (for example `includeSelectors: ["nav"]` to keep navigation).
- **Relative URLs resolved** against a base URL you provide.
- **Robust on hostile input**: documents nested more than 5,000 levels deep are rejected instead of exhausting the stack.

## Install

```sh
npm install @farhnkrnapratma/markers         # or: bun add @farhnkrnapratma/markers
cargo add markers                            # Rust
```

The npm package ships prebuilt native addons as optional dependencies, so nothing is compiled on install:

| OS      | Architectures                                                   |
| ------- | --------------------------------------------------------------- |
| Linux   | x64 and arm64 (glibc and musl), armv7, ppc64le, s390x, riscv64 |
| macOS   | arm64, x64                                                      |
| Windows | x64, arm64, ia32                                                |

## Usage

### Node.js and Bun

```js
const { convert, convertAsync } = require("@farhnkrnapratma/markers");

convert("<h1>Hello</h1>"); // "# Hello"

convert(html, {
  baseUrl: "https://example.com/blog/",
  excludeSelectors: ["footer", ".ads"],
});

await convertAsync(html); // runs off the main thread
```

### Rust

```rust
use markers::{ConversionOptions, HeadingStyle};

let markdown = markers::convert("<h1>Hello</h1>");

let options = ConversionOptions::new()
    .heading_style(HeadingStyle::Setext)
    .base_url(Some("https://example.com".to_string()))
    .exclude_selectors(vec!["nav".to_string()]);
let markdown = markers::convert_with_options(html, &options)?;
```

`convert_with_options` returns an error when an include or exclude selector is not valid CSS.

## Options

| Option (Rust / JavaScript)               | Values                                                  | Default  |
| ---------------------------------------- | ------------------------------------------------------- | -------- |
| `heading_style` / `headingStyle`         | `atx` (`# Title`), `setext` (underlined)                | `atx`    |
| `link_style` / `linkStyle`               | `inline`, `referenced`                                  | `inline` |
| `code_fence` / `codeFence`               | `` ` ``, `~`                                            | `` ` ``  |
| `bullet_marker` / `bulletMarker`         | `-`, `*`, `+`                                           | `-`      |
| `base_url` / `baseUrl`                   | URL used to resolve relative links and images           | none     |
| `exclude_selectors` / `excludeSelectors` | CSS selectors to drop                                   | none     |
| `include_selectors` / `includeSelectors` | CSS selectors kept even if an exclude selector matches  | none     |

## WebAssembly

The npm package also ships a WebAssembly build with the same `convert` and `convertAsync` functions. Bundlers pick it for browsers through the package's `browser` export, which loads the module before your code runs. To load it on demand instead, import from `@farhnkrnapratma/markers/lazy`:

```js
import { convertAsync, load } from "@farhnkrnapratma/markers/lazy";

await convertAsync("<h1>Hello</h1>"); // loads the module on first use
```

`load(source)` accepts what the module should be loaded from: a URL, a `Response`, the bytes, or a compiled `WebAssembly.Module`, for runtimes such as Cloudflare Workers that cannot fetch it by URL. The file itself is exported as `@farhnkrnapratma/markers/wasm`. [`examples/wasm.html`](https://github.com/farhnkrnapratma/markers/blob/main/examples/wasm.html) shows the build in a page.

## Contributing

Bug reports and pull requests are welcome. [`CONTRIBUTING.md`](https://github.com/farhnkrnapratma/markers/blob/main/CONTRIBUTING.md) explains how to build, test and submit changes.

## License

Licensed under either of the [Apache License, Version 2.0](https://github.com/farhnkrnapratma/markers/blob/main/LICENSE-APACHE) or the [MIT License](https://github.com/farhnkrnapratma/markers/blob/main/LICENSE-MIT), at your option. Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this project by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
