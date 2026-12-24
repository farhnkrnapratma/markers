# Convert your first page

In this tutorial you convert a small web page to Markdown with Node.js, then use three options to make the result clean enough to give to an LLM. It takes about ten minutes.

## Prerequisites

- Node.js 14 or newer (or Bun).
- markers installed in an empty folder ([Installation](01-installation.md)).

## 1. Save a page

Create `page.html` in your folder. It has what most real pages have: a header, navigation, an ad and a footer around the content you want.

```html
<!doctype html>
<html>
  <head><title>Release notes</title></head>
  <body>
    <header><a href="/">Example</a></header>
    <nav><a href="/">Home</a> | <a href="/blog/">Blog</a></nav>
    <main>
      <h1>Release notes</h1>
      <p>Version 2 adds <strong>tables</strong> and <a href="/docs/tables">task lists</a>.</p>
      <ul>
        <li><input type="checkbox" checked> Tables</li>
        <li><input type="checkbox"> Footnotes</li>
      </ul>
      <p class="ad">Buy the pro plan!</p>
      <p>See the <a href="/docs/tables">table guide</a> for details.</p>
    </main>
    <footer>© 2026 Example</footer>
  </body>
</html>
```

## 2. Convert it

Create `first.mjs`. `convert` takes HTML as a string and returns Markdown:

```js
import { readFileSync } from "node:fs";
import { convert } from "@farhnkrnapratma/markers";

const html = readFileSync("page.html", "utf8");
console.log(convert(html));
```

Run it:

```sh
node first.mjs
```

Output:

```md
[Example](/)

# Release notes

Version 2 adds **tables** and [task lists](/docs/tables).

- [x] Tables
- [ ] Footnotes

Buy the pro plan!

See the [table guide](/docs/tables) for details.

© 2026 Example
```

Notice what happened without any options:

- `<head>` and `<nav>` are gone. markers always drops elements that hold no readable content ([HTML elements](../03-reference/03-html-elements.md#dropped)).
- The checkboxes became a task list, and `<strong>` became `**bold**`.
- The links are still relative (`/docs/tables`), and the header, ad and footer are still there.

## 3. Resolve the links

An LLM, or anyone reading the Markdown elsewhere, cannot follow `/docs/tables`. Pass the page's address as `baseUrl`, and relative URLs are resolved against it:

```js
import { readFileSync } from "node:fs";
import { convert } from "@farhnkrnapratma/markers";

const html = readFileSync("page.html", "utf8");
console.log(convert(html, { baseUrl: "https://example.com/" }));
```

```sh
node base-url.mjs
```

Output:

```md
[Example](https://example.com/)

# Release notes

Version 2 adds **tables** and [task lists](https://example.com/docs/tables).

- [x] Tables
- [ ] Footnotes

Buy the pro plan!

See the [table guide](https://example.com/docs/tables) for details.

© 2026 Example
```

## 4. Drop the page chrome

`excludeSelectors` takes CSS selectors. Every element that matches is dropped with its content:

```js
import { readFileSync } from "node:fs";
import { convert } from "@farhnkrnapratma/markers";

const html = readFileSync("page.html", "utf8");
console.log(
  convert(html, {
    baseUrl: "https://example.com/",
    excludeSelectors: ["header", "footer", ".ad"],
  }),
);
```

```sh
node exclude.mjs
```

Output:

```md
# Release notes

Version 2 adds **tables** and [task lists](https://example.com/docs/tables).

- [x] Tables
- [ ] Footnotes

See the [table guide](https://example.com/docs/tables) for details.
```

Only the content is left.

## 5. Move the URLs out of the text

`linkStyle: "referenced"` writes each link as `[text][n]` and lists the URLs at the end. The text reads without interruption, and a URL used twice is written once:

```js
import { readFileSync } from "node:fs";
import { convert } from "@farhnkrnapratma/markers";

const html = readFileSync("page.html", "utf8");
console.log(
  convert(html, {
    baseUrl: "https://example.com/",
    excludeSelectors: ["header", "footer", ".ad"],
    linkStyle: "referenced",
  }),
);
```

```sh
node referenced.mjs
```

Output:

```md
# Release notes

Version 2 adds **tables** and [task lists][1].

- [x] Tables
- [ ] Footnotes

See the [table guide][1] for details.

[1]: https://example.com/docs/tables
```

## What you learned

- `convert(html)` returns Markdown and drops non-content elements by itself.
- `baseUrl` resolves relative links; `excludeSelectors` removes what you do not want; `linkStyle` controls where URLs go.

## Next steps

- [Convert a web page for an LLM](../02-guides/01-convert-a-web-page-for-an-llm.md): fetch a real page and convert it.
- [Options](../03-reference/02-options.md): every option, with before and after.

---

← [Installation](01-installation.md) · [Index](../README.md) · [Convert your first page in Rust](03-convert-your-first-page-in-rust.md) →
