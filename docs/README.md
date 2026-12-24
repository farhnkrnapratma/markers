# Documentation

markers converts HTML to clean GitHub Flavored Markdown. It is built for turning web pages into text for large language models: page chrome and non-text elements are dropped, unsafe links are removed, and CSS selectors pick the content to keep. It runs as a native addon in Node.js and Bun, as WebAssembly in browsers and Workers, and as a Rust crate.

| Section | Read it to |
| --- | --- |
| [Getting started](01-getting-started/README.md) | Install markers and convert a first page |
| [Guides](02-guides/README.md) | Convert pages for LLMs, choose selectors, run in browsers and Workers, use the Rust crate, handle untrusted HTML |
| [Reference](03-reference/README.md) | Look up the JavaScript API, every option with before and after, how each HTML element converts, the Rust API, errors and limits |
| [Topics](04-topics/README.md) | Know the limitations, and fix common problems |
