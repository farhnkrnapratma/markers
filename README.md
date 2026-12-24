<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/markers-wordmark-lockup-dark.svg">
    <img src="assets/logo/markers-wordmark-lockup.svg" alt="Markers" width="534">
  </picture>
</p>

# markers

[![CircleCI](https://dl.circleci.com/status-badge/img/circleci/stZqvYiNAK17m5zy7ERCb/5KDDkHQnUroSHKP957pxaW/tree/main.svg?style=svg)](https://dl.circleci.com/status-badge/redirect/circleci/stZqvYiNAK17m5zy7ERCb/5KDDkHQnUroSHKP957pxaW/tree/main) [![codecov](https://codecov.io/gh/farhnkrnapratma/markers/graph/badge.svg)](https://codecov.io/gh/farhnkrnapratma/markers) [![npm](https://img.shields.io/npm/v/@farhnkrnapratma/markers?label=npm)](https://www.npmjs.com/package/@farhnkrnapratma/markers) [![crates.io](https://img.shields.io/crates/v/markers?label=crates.io)](https://crates.io/crates/markers) [![docs.rs](https://img.shields.io/docsrs/markers)](https://docs.rs/markers) [![Conventional Commits](https://img.shields.io/badge/Conventional_Commits-1.0.0-fe5196?logo=conventionalcommits&logoColor=white)](https://www.conventionalcommits.org) [![Built with Nix](https://img.shields.io/badge/built_with-Nix-5277C3?logo=nixos&logoColor=white)](https://nixos.org) ![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)

Converts HTML to clean GitHub Flavored Markdown. It is built for turning web pages into text for large language models: page chrome and non-text elements are dropped, unsafe links are removed, and CSS selectors let you keep only the content you want. The converter is written in Rust and is available as a Rust crate, as an npm package for Node.js and Bun, and as WebAssembly for browsers.

> **Alpha.** The API may still change before 1.0.0.

## Features

- **GitHub Flavored Markdown output**: headings, lists, task lists, tables, blockquotes, code blocks, strikethrough, links and images, plus definition lists, `<details>`, figures and abbreviations.
- **Clean text for LLMs**: `<head>`, `<script>`, `<style>`, `<noscript>`, `<template>`, `<nav>`, `<svg>`, `<iframe>`, `<object>`, `<canvas>` and `<select>` are dropped, and `javascript:` links are removed while their text is kept.
- **Selectors**: drop more of a page with CSS selectors, and keep elements that would be dropped by naming them (for example `includeSelectors: ["nav"]` to keep navigation).
- **Relative URLs resolved** against a base URL you provide.
- **Robust on hostile input**: documents nested more than 5,000 levels deep are converted as plain text instead of exhausting the stack.

## Install

```sh
npm install @farhnkrnapratma/markers         # or: bun add @farhnkrnapratma/markers
cargo add markers                            # Rust
```

The npm package ships prebuilt native addons for Linux, macOS and Windows, and WebAssembly for browsers.

## Usage

```js
const { convert } = require("@farhnkrnapratma/markers");

convert("<h1>Hello</h1>"); // "# Hello"
```

## Documentation

The documentation and a browser playground are online at [markers.fkp.my.id](https://markers.fkp.my.id); the site's source is in [`website/`](website).

- [Getting started](https://github.com/farhnkrnapratma/markers/blob/main/docs/01-getting-started/README.md): installation and a first conversion in Node.js, Bun, browsers and Rust
- [Guides](https://github.com/farhnkrnapratma/markers/blob/main/docs/02-guides/README.md): converting pages for LLMs, choosing selectors, browsers and Workers, Rust, untrusted HTML
- [Reference](https://github.com/farhnkrnapratma/markers/blob/main/docs/03-reference/README.md): the JavaScript API, every option with before and after, HTML elements, the Rust API, errors and limits
- [Limitations](https://github.com/farhnkrnapratma/markers/blob/main/docs/04-topics/01-limitations.md) and [troubleshooting](https://github.com/farhnkrnapratma/markers/blob/main/docs/04-topics/02-troubleshooting.md)

## Contributing

Bug reports and pull requests are welcome. [`CONTRIBUTING.md`](https://github.com/farhnkrnapratma/markers/blob/main/CONTRIBUTING.md) explains how to build, test and submit changes.

## License

Licensed under either of the [Apache License, Version 2.0](https://github.com/farhnkrnapratma/markers/blob/main/LICENSE-APACHE) or the [MIT License](https://github.com/farhnkrnapratma/markers/blob/main/LICENSE-MIT), at your option. Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this project by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
