# Use markers in Cloudflare Workers

Convert pages inside a Cloudflare Worker. Use this to run markers at the edge, next to the pages you fetch.

## Prerequisites

- A Worker project (`npm create cloudflare@latest`) with markers installed.

## Steps

1. **Import the `.wasm` file.** Workers cannot fetch their own modules by URL. Importing the file makes the runtime compile it, and you pass the compiled module to `load`:

   ```ts
   import wasm from "@farhnkrnapratma/markers/wasm";
   import { convert, load } from "@farhnkrnapratma/markers/lazy";

   const ALLOWED = new Set(["example.com", "docs.example.com"]);

   export default {
     async fetch(request: Request): Promise<Response> {
       const target = new URL(new URL(request.url).searchParams.get("url") ?? "");
       if (!ALLOWED.has(target.hostname)) return new Response("host not allowed", { status: 400 });

       await load(wasm);
       const page = await fetch(target);
       return new Response(convert(await page.text(), { baseUrl: page.url }));
     },
   };
   ```

2. **Check the target host.** The allow-list keeps the Worker from fetching anything a caller asks for ([Handle untrusted HTML › Fetching pages](07-handle-untrusted-html.md#fetching-pages)).

3. **Run it locally and try it:**

   ```sh
   npx wrangler dev
   curl "http://localhost:8787/?url=https://example.com/"
   ```

   The response body is the page as Markdown, and a host outside the allow-list gets `host not allowed` with status 400.

`load` runs once per isolate; later calls return the same promise, so calling it on every request costs nothing after the first.

> **Not verified in workerd here.** The documentation build does not run Wrangler or workerd. `load` with compiled bytes and `convert` from `/lazy` are verified in Node.js in [Use the WebAssembly build in Node.js](05-use-the-webassembly-build-in-nodejs.md).

## Troubleshooting

- **`load` fails with a fetch error:** you passed nothing or a URL. In a Worker, pass the imported module.

## See also

- [JavaScript API](../03-reference/01-javascript-api.md)

---

← [Use markers in a browser](03-use-markers-in-a-browser.md) · [Index](../README.md) · [Use the WebAssembly build in Node.js](05-use-the-webassembly-build-in-nodejs.md) →
