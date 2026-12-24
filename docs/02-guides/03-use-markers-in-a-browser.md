# Use markers in a browser

Run markers in a web page through its WebAssembly build. Use this to convert HTML on the client, for example the page the user is looking at.

## Prerequisites

- markers installed ([Installation](../01-getting-started/01-installation.md)).
- A bundler that honours the `browser` export condition: Vite, webpack, esbuild or Bun.

The WebAssembly build has the same `convert` and `convertAsync`, with the same output, as the native addon. The module is about 1.6 MB (610 KB gzip).

## Option 1: load it with your code

Import the package as usual. With the `browser` condition, your bundler picks the WebAssembly build, which loads the module with a top-level `await` before your code runs, so `convert` works right away:

```js
import { convert } from "@farhnkrnapratma/markers";

const markdown = convert(document.querySelector("article").outerHTML);
```

## Option 2: load it on demand

`@farhnkrnapratma/markers/lazy` keeps the module out of your initial bundle. `convertAsync` loads it on first use:

```js
import { convertAsync } from "@farhnkrnapratma/markers/lazy";

const markdown = await convertAsync(document.querySelector("article").outerHTML);
```

To load it ahead of time, call `load()`; after it resolves, the synchronous `convert` from `/lazy` works too. With no argument, `load` fetches `markers_bg.wasm` next to the module, which works when your bundler copies that file. Otherwise, tell it where the file is. With Vite, import its URL:

```js
import wasmUrl from "@farhnkrnapratma/markers/wasm?url";
import { convert, load } from "@farhnkrnapratma/markers/lazy";

await load(wasmUrl);
const markdown = convert(document.body.innerHTML);
```

`load` accepts a URL or string, a `Response` or a promise of one, bytes, or a compiled `WebAssembly.Module` ([JavaScript API › load](../03-reference/01-javascript-api.md#load)).

`markdown` holds the same Markdown the native addon gives for that HTML ([Convert your first page](../01-getting-started/02-convert-your-first-page.md) shows the output for a full page).

> **Not verified in a browser here.** These snippets need a bundler and a browser, which the documentation build does not run. The same `/lazy` API, `load` and output are verified in Node.js in [Use the WebAssembly build in Node.js](05-use-the-webassembly-build-in-nodejs.md).

## Troubleshooting

- **`Cannot read properties of undefined (reading '__wbindgen_free')`:** `convert` from `/lazy` ran before the module loaded. `await load()` first, or use `convertAsync` ([Troubleshooting](08-troubleshooting.md#cannot-read-properties-of-undefined-reading-__wbindgen_free)).
- **A 404 for `markers_bg.wasm`:** your bundler did not copy the file. Pass its URL to `load`, as in the Vite example.

## See also

- [`examples/wasm.html`](https://github.com/farhnkrnapratma/markers/blob/main/examples/wasm.html): the build in a plain page, without a bundler.
- [Use the WebAssembly build in Node.js](05-use-the-webassembly-build-in-nodejs.md): the same API, run where you can test it.

---

← [Choose selectors](02-choose-selectors.md) · [Index](../README.md) · [Use markers in Cloudflare Workers](04-use-markers-in-cloudflare-workers.md) →
