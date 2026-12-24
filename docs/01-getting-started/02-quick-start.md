# Quick start

## Node.js and Bun

```ts
import { convert } from "@farhnkrnapratma/markers";

const html = `
  <nav><a href="/">Home</a></nav>
  <h1>Release notes</h1>
  <p>Read the <a href="/docs/intro">intro</a>.</p>
  <p class="ad">Buy now!</p>`;

convert(html, { baseUrl: "https://example.com/", excludeSelectors: [".ad"] });
```

```md
# Release notes

Read the [intro](https://example.com/docs/intro).
```

The `<nav>` is dropped without being asked; `.ad` is dropped by the selector, and the relative link is resolved against `baseUrl`. `convertAsync` does the same off the main thread and returns a promise.

## In a browser

With a bundler, the same import loads WebAssembly before your code runs:

```ts
import { convert } from "@farhnkrnapratma/markers";

const markdown = convert(document.querySelector("article")!.outerHTML);
```

## Rust

```rust
use markers::{ConversionOptions, HeadingStyle};

let markdown = markers::convert("<h1>Hello</h1>");
assert_eq!(markdown, "# Hello");

let options = ConversionOptions::new()
    .heading_style(HeadingStyle::Setext)
    .exclude_selectors(vec!["footer".to_string()]);
let markdown = markers::convert_with_options("<h1>Hello</h1><footer>x</footer>", &options)?;
assert_eq!(markdown, "Hello\n=====");
```
