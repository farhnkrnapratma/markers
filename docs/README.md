# Documentation

markers converts HTML to clean GitHub Flavored Markdown, for turning web pages into text for large language models. Start with Getting started if you are new; look things up in Reference.

## Getting started

Tutorials: follow them from the top to learn markers.

| Page | Use this when |
| --- | --- |
| [Installation](01-getting-started/01-installation.md) | You want to install markers for Node.js, Bun, browsers or Rust and check that it works |
| [Convert your first page](01-getting-started/02-convert-your-first-page.md) | You are new and want to see what markers does, step by step, in JavaScript |
| [Convert your first page in Rust](01-getting-started/03-convert-your-first-page-in-rust.md) | You are new and use Rust |

## Guides

How-to guides: each solves one task.

| Page | Use this when |
| --- | --- |
| [Convert a web page for an LLM](02-guides/01-convert-a-web-page-for-an-llm.md) | You fetch real pages and want compact Markdown for a model |
| [Choose selectors](02-guides/02-choose-selectors.md) | The output has parts you do not want, or misses parts you do |
| [Use markers in a browser](02-guides/03-use-markers-in-a-browser.md) | You convert HTML on the client, with a bundler |
| [Use markers in Cloudflare Workers](02-guides/04-use-markers-in-cloudflare-workers.md) | You convert pages in a Worker |
| [Use the WebAssembly build in Node.js](02-guides/05-use-the-webassembly-build-in-nodejs.md) | Your platform has no native addon, or you test browser code in Node.js |
| [Use the Rust crate](02-guides/06-use-the-rust-crate.md) | You configure conversions in Rust or convert on several threads |
| [Handle untrusted HTML](02-guides/07-handle-untrusted-html.md) | You convert pages you do not control |
| [Troubleshooting](02-guides/08-troubleshooting.md) | Something does not work and you want the fix |

## Reference

Exact facts, for looking things up.

| Page | Use this when |
| --- | --- |
| [JavaScript API](03-reference/01-javascript-api.md) | You need the signature of `convert`, `convertAsync` or `load`, or the entry points |
| [Options](03-reference/02-options.md) | You want to know what an option does, with before and after |
| [HTML elements](03-reference/03-html-elements.md) | You want to know how an element converts |
| [Rust API](03-reference/04-rust-api.md) | You need the crate's functions, fields and features |
| [Errors and limits](03-reference/05-errors-and-limits.md) | You got an error message, or want the built-in limits |

## Explanation

Background: why markers works the way it does.

| Page | Use this when |
| --- | --- |
| [How conversion works](04-explanation/01-how-conversion-works.md) | You want to understand the pipeline from HTML to Markdown |
| [Text escaping](04-explanation/02-text-escaping.md) | You wonder why so little is escaped, and why that is safe |
| [Limitations](04-explanation/03-limitations.md) | The output differs from what you expected |
