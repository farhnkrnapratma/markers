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

The join is a simple one: `..` and `.` segments are kept as written, and a `#fragment` or `?query` replaces the base's trailing slash. Pass the page's final URL, after redirects, as in the example above. See [Limitations](../04-topics/01-limitations.md#relative-urls).

## Preparing pages for LLMs

- Convert only the main content when you can: `excludeSelectors: ["header", "footer", "aside", ".cookie-banner"]` removes most chrome.
- `linkStyle: "referenced"` moves URLs to the end, so the text reads without them and a repeated URL is written once.
- Markdown punctuation in text is not escaped, so a paragraph that starts with `# ` or `1. ` reads as a heading or a list ([Limitations](../04-topics/01-limitations.md#text-is-not-escaped)). That is harmless for LLM input, but matters if you render the Markdown again.

## Off the main thread

`convertAsync(html, options?)` returns a promise. In Node.js and Bun it converts on a worker thread from libuv's pool, so a large page does not block the event loop. In the WebAssembly build it converts on the calling thread; it only waits for the module to load first.
