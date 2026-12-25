# Changelog

All notable changes are listed here, newest first. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow ZeroVer: the major is always 0, so every version is `0.y.z` or a pre-release of one (`0.y.z-alpha.N`, `-beta.N`, `-rc.N`).

## [Unreleased]

## [0.1.0-alpha.1] - 2027-01-02

The first release of markers: an HTML to GitHub Flavored Markdown converter that keeps the text an LLM needs and drops the rest.

### Added

- Conversion of headings, paragraphs, lists, task lists, tables, code blocks, quotes, links and images to GitHub Flavored Markdown, with punctuation escaped only where it would change the meaning.
- Noise removal for LLMs: scripts, styles, navigation, SVG and other non-text elements are dropped by default, and options take CSS selectors to drop more or keep what is dropped. Relative URLs are resolved against the page's address.
- Protection for hostile pages: `javascript:` and `data:` links are removed, text cannot turn into HTML, and deep nesting cannot exhaust the stack. The text escaping is proven in Lean.
- The npm package `@farhnkrnapratma/markers`: a prebuilt native addon for Node.js and Bun on Linux (x64 and arm64, glibc), macOS (x64 and arm64) and Windows (x64 and arm64), and a WebAssembly build for browsers, Workers and other platforms, with the same output.
- The Rust crate `markers`, with `convert` and `convert_with_options`.
- Documentation: installation, first conversions in Node.js and Rust, guides for LLM input, selectors, browsers, Cloudflare Workers, WebAssembly in Node.js, the Rust crate and untrusted HTML, a reference for the JavaScript and Rust APIs, options, HTML elements, errors and limits, and explanations of how conversion and escaping work and their limitations.

[Unreleased]: https://github.com/farhnkrnapratma/markers/compare/v0.1.0-alpha.1...develop
[0.1.0-alpha.1]: https://github.com/farhnkrnapratma/markers/releases/tag/v0.1.0-alpha.1
