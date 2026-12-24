# Convert a web page for an LLM

Fetch a page, keep only its content, and turn it into compact Markdown for a language model. Use this when you feed web pages to an LLM, for example for retrieval or summarizing.

## Prerequisites

- markers installed ([Installation](../01-getting-started/01-installation.md)).
- Node.js 18 or newer, for the built-in `fetch`.

## Steps

1. **Fetch the page and convert it.** Pass `response.url` as `baseUrl`: it is the final address after redirects, so relative links resolve to the right place. Exclude the chrome most sites share:

   ```js
import { convert } from "@farhnkrnapratma/markers";

const response = await fetch(process.argv[2]);
const markdown = convert(await response.text(), {
  baseUrl: response.url,
  excludeSelectors: ["header", "footer", "aside", ".ad"],
});
console.log(markdown);
```

2. **Run it** with the page's address. Here it runs against a local copy of the tutorial page:

   ```sh
node fetch-page.mjs http://localhost:5171/blog/release-notes/
```

   Output:

```md
# Release notes

Version 2 adds **tables** and [task lists](http://localhost:5171/docs/tables).

- [x] Tables
- [ ] Footnotes

See the [table guide](http://localhost:5171/docs/tables) for details.
```

3. **Adjust the selectors to the site.** Prefer stable hooks: landmark elements (`header`, `footer`, `aside`), roles (`[role=banner]`) and ids, rather than generated class names. See [Choose selectors](02-choose-selectors.md).

4. **Optionally, move URLs to the end** with `linkStyle: "referenced"`. The model reads the text without URLs in the way, and a repeated URL is written once ([Options › linkStyle](../03-reference/02-options.md#linkstyle)).

## Large pages: convert off the main thread

`convertAsync` takes the same arguments and returns a promise. In Node.js and Bun it converts on a worker thread from libuv's pool, so a large page does not block your server:

```js
import { convertAsync } from "@farhnkrnapratma/markers";

const markdown = await convertAsync("<h2>Converted on a worker thread</h2>");
console.log(markdown);
```

Output:

```md
## Converted on a worker thread
```

In the WebAssembly build, `convertAsync` converts on the calling thread; it only waits for the module to load.

## How relative URLs are resolved

Without `baseUrl`, URLs stay as written. With it, they are resolved as a browser does (RFC 3986), including `..` and `#fragment`:

```js
import { convert } from "@farhnkrnapratma/markers";

const html = '<a href="/docs">docs</a> <a href="../a">up</a> <a href="#f">here</a> <img src="logo.png" alt="logo">';
console.log(convert(html));
console.log(convert(html, { baseUrl: "https://example.com/blog/post/" }));
```

Output:

```md
[docs](/docs) [up](../a) [here](#f) ![logo](logo.png)
[docs](https://example.com/docs) [up](https://example.com/blog/a) [here](https://example.com/blog/post/#f) ![logo](https://example.com/blog/post/logo.png)
```

## Troubleshooting

- **Navigation or footers are still in the output:** only `<nav>` is dropped by default. Add the page's own chrome to `excludeSelectors`.
- **Content is missing:** the page may build its content with JavaScript. markers reads the HTML it is given; render the page first, for example in a headless browser.
- **`Invalid baseUrl`:** `baseUrl` must be absolute, such as `https://example.com/` ([Errors and limits](../03-reference/05-errors-and-limits.md)).
- **Only fetch URLs you trust.** A server that fetches any URL a user sends can be made to reach internal hosts ([Handle untrusted HTML](07-handle-untrusted-html.md#fetching-pages)).

## See also

- [Choose selectors](02-choose-selectors.md)
- [HTML elements](../03-reference/03-html-elements.md): what is kept and what is dropped.

---

← [Convert your first page in Rust](../01-getting-started/03-convert-your-first-page-in-rust.md) · [Index](../README.md) · [Choose selectors](02-choose-selectors.md) →
