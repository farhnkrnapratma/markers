# Handle untrusted HTML

What markers does with hostile input, and what you still have to do. Use this when you convert pages you do not control.

## Prerequisites

- A working conversion ([Convert your first page](../01-getting-started/02-convert-your-first-page.md)).

## Unsafe links are removed

Links and images whose URL starts with `javascript:`, `vbscript:`, `data:`, `file:` or `blob:` are removed, in any letter case and after leading spaces or control characters. A link keeps its text; an image is dropped. Every other URL, including relative ones and `http:`, is kept:

```js
import { convert } from "@farhnkrnapratma/markers";

console.log(convert('<a href="javascript:alert(1)">click</a>'));
console.log(convert('<a href=" JaVaScRiPt:alert(1)">mixed case</a>'));
console.log(JSON.stringify(convert('<img src="data:image/png;base64,AAAA" alt="pixel">')));
console.log(convert('<a href="http://example.com/">plain http is kept</a>'));
```

Output:

```md
click
mixed case
""
[plain http is kept](http://example.com/)
```

## Text cannot become HTML

A few inline elements without a Markdown form are written as HTML: `<abbr title>`, `<mark>`, `<sub>`, `<sup>` and `<kbd>`. Their attributes are escaped, and text that looks like a tag is escaped too, so a page cannot add its own HTML to the output:

```js
import { convert } from "@farhnkrnapratma/markers";

console.log(convert('<p><abbr title="Hyper&quot;Text">HTML</abbr> and <kbd>Ctrl</kbd></p>'));
console.log(convert("<p>&lt;script&gt;alert(1)&lt;/script&gt;</p>"));
```

Output:

```md
<abbr title="Hyper&quot;Text">HTML</abbr> and <kbd>Ctrl</kbd>
\<script>alert(1)\</script>
```

If you render the Markdown to HTML for people to read, still run that HTML through a sanitizer, as you would for any Markdown.

## Deep nesting cannot exhaust the stack

A document nested more than 5,000 elements deep is not parsed as a tree. Its tags are stripped and the remaining text is converted, with each block (heading, paragraph, list item, …) kept as its own paragraph and `<br>` kept as a line break:

```js
import { convert } from "@farhnkrnapratma/markers";

const depth = 6000;
const html = "<div>".repeat(depth) + "<h1>Deep</h1><p>text</p>" + "</div>".repeat(depth);
console.log(JSON.stringify(convert(html)));
```

Output:

```text
"Deep\n\ntext"
```

Below that depth, elements more than 256 levels deep are not walked for structure: their text is kept as plain paragraphs, one per block, with `<br>` as a line break. Inside a table cell or a link those breaks become spaces, so the table and the link stay on one line.

## Cap the input size yourself

There is no size limit: time and memory grow with the page. Check `Content-Length` or the body length before converting, and in Node.js use `convertAsync` so a large page does not block the event loop.

## Fetching pages

markers never fetches anything. When you fetch pages for it, do not fetch URLs taken from user input without checking them, or a request could reach internal hosts. Use an allow-list of hosts, as in [Use markers in Cloudflare Workers](04-use-markers-in-cloudflare-workers.md).

## Troubleshooting

- **A link lost its URL and only its text is left:** its URL used a blocked scheme (`javascript:`, `vbscript:`, `data:`, `file:`, `blob:`). That is intended; there is no option to keep it.
- **An image disappeared:** its `src` used one of those schemes, often an inline `data:` image. Images are dropped whole, because an image without its URL has nothing to show.
- **The output contains `<abbr>`, `<kbd>` or `<sup>` tags:** those elements have no Markdown form, so they are written as HTML with their text and attributes escaped. If you render the Markdown for people, use a Markdown renderer that sanitizes HTML, or one that allows only these tags.
- **A huge or deeply nested page converts slowly or loses its structure:** cap the input size, and see [Errors and limits](../03-reference/05-errors-and-limits.md#limits) for the nesting limits.

## See also

- [Text escaping](../04-explanation/02-text-escaping.md): why escaping is safe, and how it is proven.
- [Errors and limits](../03-reference/05-errors-and-limits.md)

---

← [Use the Rust crate](06-use-the-rust-crate.md) · [Index](../README.md) · [Troubleshooting](08-troubleshooting.md) →
