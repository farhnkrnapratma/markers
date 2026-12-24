# Use the WebAssembly build in Node.js

Use the WebAssembly build instead of the native addon in Node.js. Use this on a platform without a prebuilt addon, or to test browser code in Node.js.

## Prerequisites

- markers installed ([Installation](../01-getting-started/01-installation.md)).
- Node.js 20.6 or newer, for `import.meta.resolve`.

## Steps

1. **Read the module and load it.** Node.js has no URL to fetch the module from, so read the file and pass the bytes to `load`. `@farhnkrnapratma/markers/wasm` resolves to the file inside the package:

   ```js
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { convert, load } from "@farhnkrnapratma/markers/lazy";

const wasmPath = fileURLToPath(import.meta.resolve("@farhnkrnapratma/markers/wasm"));
await load(readFileSync(wasmPath));
console.log(convert("<h1>Hello from WebAssembly</h1>"));
```

2. **Run it:**

   ```sh
   node wasm-node.mjs
   ```

   Output:

```md
# Hello from WebAssembly
```

After `load` resolves, both `convert` and `convertAsync` from `/lazy` work, and later `load` calls return the same promise:

```js
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { convertAsync } from "@farhnkrnapratma/markers/lazy";
import { load } from "@farhnkrnapratma/markers/lazy";

// In a browser, convertAsync loads the module by itself; Node.js has no URL to fetch it from.
await load(readFileSync(fileURLToPath(import.meta.resolve("@farhnkrnapratma/markers/wasm"))));
console.log(await convertAsync("<p>Loaded <em>once</em>, reused after.</p>"));
```

Output:

```md
Loaded *once*, reused after.
```

## Troubleshooting

Calling `convert` from `/lazy` before `load` resolves throws:

```js
import { convert } from "@farhnkrnapratma/markers/lazy";

try {
  convert("<h1>Too early</h1>");
} catch (error) {
  console.log(error.message);
}
```

Output:

```text
Cannot read properties of undefined (reading '__wbindgen_free')
```

`await load(...)` first, or use `convertAsync`.

## See also

- [Use markers in a browser](03-use-markers-in-a-browser.md)

---

← [Use markers in Cloudflare Workers](04-use-markers-in-cloudflare-workers.md) · [Index](../README.md) · [Use the Rust crate](06-use-the-rust-crate.md) →
