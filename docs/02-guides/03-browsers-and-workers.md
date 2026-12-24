# Browsers and Workers

The npm package ships a WebAssembly build with the same `convert` and `convertAsync` as the native addon, and the same output.

## With a bundler

Bundlers that honour the `browser` export condition pick the WebAssembly build for `import … from "@farhnkrnapratma/markers"`. It loads the module (1.6 MB, 610 KB gzip) with a top-level `await` before your code runs, so `convert` works right away.

## Loading on demand

`@farhnkrnapratma/markers/lazy` keeps the module out of the initial bundle:

```ts
import { convertAsync, load } from "@farhnkrnapratma/markers/lazy";

await convertAsync("<h1>Hello</h1>"); // loads the module on first use
```

`load(source?)` loads it without converting. Call `convert` from `/lazy` only after `load()` has resolved; before that it throws. With no argument, `load` fetches `markers_bg.wasm` next to the module, which works when your bundler copies it. Otherwise pass what to load from:

| Source | Use |
| --- | --- |
| A URL or string | Where the `.wasm` file is served |
| A `Response` or `Promise<Response>` | A `fetch` you made yourself |
| Bytes (`ArrayBuffer`, typed array) | A file you read, as in Node.js |
| A `WebAssembly.Module` | A module the runtime compiled for you, as in Cloudflare Workers |

The file is exported as `@farhnkrnapratma/markers/wasm`. With Vite, import its URL:

```ts
import wasmUrl from "@farhnkrnapratma/markers/wasm?url";
import { convert, load } from "@farhnkrnapratma/markers/lazy";

await load(wasmUrl);
```

## Cloudflare Workers

Workers cannot fetch their own modules by URL; import the `.wasm` file so the runtime compiles it, and pass the module to `load`:

```ts
import wasm from "@farhnkrnapratma/markers/wasm";
import { convert, load } from "@farhnkrnapratma/markers/lazy";

export default {
  async fetch(request: Request): Promise<Response> {
    await load(wasm);
    const page = await fetch(new URL(request.url).searchParams.get("url")!);
    return new Response(convert(await page.text(), { baseUrl: page.url }));
  },
};
```

Only fetch URLs you trust in such a Worker, or check them first, so it cannot be used to reach other hosts on your behalf.

## Node.js without the native addon

To use the WebAssembly build in Node.js, for example on a platform without a prebuilt addon, read the file and pass the bytes:

```ts
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { convert, load } from "@farhnkrnapratma/markers/lazy";

await load(readFileSync(fileURLToPath(import.meta.resolve("@farhnkrnapratma/markers/wasm"))));
convert("<h1>Hi</h1>"); // "# Hi"
```

[`examples/wasm.html`](https://github.com/farhnkrnapratma/markers/blob/main/examples/wasm.html) shows the build in a plain page.
