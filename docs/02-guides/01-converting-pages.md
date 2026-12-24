# Converting pages

`convert(html, options?)` takes a whole page or a fragment and returns Markdown.

```ts
import { convert } from "@farhnkrnapratma/markers";

const response = await fetch("https://example.com/blog/post/");
const markdown = convert(await response.text(), { baseUrl: response.url });
```

## What is dropped

These elements and everything inside them are always dropped, because they hold no readable text: `<head>`, `<script>`, `<style>`, `<noscript>`, `<template>`, `<nav>`, `<svg>`, `<iframe>`, `<object>`, `<canvas>` and `<select>`. Comments are dropped too.

Other elements without a Markdown form keep their text and lose their markup: `<form>`, `<label>`, `<button>` and `<textarea>` contribute their text, `<input>` contributes nothing (except checkboxes in lists, which become task list items), and `<video>` and `<audio>` are dropped. `<picture>` keeps its `<img>`.

Drop more with `excludeSelectors`, and keep a dropped element with `includeSelectors` ([Choosing selectors](02-choosing-selectors.md)).

## What is kept

Headings, paragraphs, lists and task lists, tables, blockquotes, code blocks with their language, links, images, emphasis, strikethrough, line breaks and thematic breaks become their GitHub Flavored Markdown form. Definition lists, `<details>`, `<figure>` and a few inline elements have their own conversions, listed in [HTML elements](../03-reference/03-elements.md).

Whitespace is collapsed as a browser would: runs of spaces and newlines in text become one space, except inside `<pre>`.

## Relative URLs

Without `baseUrl`, links and images keep their URLs as written. With it, relative URLs are joined to it:

```ts
convert('<a href="/docs">docs</a> <img src="logo.png" alt="logo">', { baseUrl: "https://example.com/blog/" });
// "[docs](https://example.com/docs) ![logo](https://example.com/blog/logo.png)"
```

URLs are resolved as browsers do (RFC 3986): `../a` against `https://example.com/blog/post/` gives `https://example.com/blog/a`, `#f` gives `https://example.com/blog/post/#f`, and `//cdn.example/x` takes the base's scheme. `baseUrl` must be an absolute URL such as `https://example.com/`; anything else throws. Pass the page's final URL, after redirects, as in the example above.

## Preparing pages for LLMs

- Convert only the main content when you can: `excludeSelectors: ["header", "footer", "aside", ".cookie-banner"]` removes most chrome.
- `linkStyle: "referenced"` moves URLs to the end, so the text reads without them and a repeated URL is written once.
- Text stays readable: punctuation is escaped only where it would change the Markdown, such as `# ` or `1. ` at the start of a paragraph or a pair of `*` that would make emphasis. `snake_case`, `a*b` and `C:\path` are written as they are ([HTML elements](../03-reference/03-elements.md#text)).

## Off the main thread

`convertAsync(html, options?)` returns a promise. In Node.js and Bun it converts on a worker thread from libuv's pool, so a large page does not block the event loop. In the WebAssembly build it converts on the calling thread; it only waits for the module to load first.
