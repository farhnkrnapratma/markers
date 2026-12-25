# JavaScript API

Every export of the npm package, by entry point.

## Prerequisites

- markers installed for Node.js or Bun ([Installation](../01-getting-started/01-installation.md)). The browser and Workers entry points are set up in [Use markers in a browser](../02-guides/03-use-markers-in-a-browser.md) and [Use markers in Cloudflare Workers](../02-guides/04-use-markers-in-cloudflare-workers.md).

## Entry points

| Import | Runs on |
| --- | --- |
| `@farhnkrnapratma/markers` | Node.js and Bun: the native addon. Browsers (`browser` condition): WebAssembly, loaded before your code runs |
| `@farhnkrnapratma/markers/lazy` | WebAssembly, loaded by `load()` or by the first `convertAsync` |
| `@farhnkrnapratma/markers/wasm` | The `.wasm` file itself, to pass to `load` |

## `convert`

```ts
convert(html: string, options?: ConversionOptions | null): string
```

Converts `html` and returns Markdown. Throws an `Error` for an invalid option or selector ([Errors and limits](05-errors-and-limits.md)). From `/lazy`, it throws until `load()` has resolved.

## `convertAsync`

```ts
convertAsync(html: string, options?: ConversionOptions | null): Promise<string>
```

The same conversion, returned as a promise. The native addon converts on a libuv worker thread. From `/lazy`, it loads the module first if needed. Rejects for an invalid option or selector.

## `load`

Only exported from `/lazy`.

```ts
load(input?: WasmSource): Promise<void>

type WasmSource = WebAssembly.Module | BufferSource | Response | Promise<Response> | URL | string;
```

| `input` | Use |
| --- | --- |
| (none) | Fetch `markers_bg.wasm` next to the module |
| `URL` or `string` | Where the `.wasm` file is served |
| `Response` or `Promise<Response>` | A `fetch` you made yourself |
| `BufferSource` (`ArrayBuffer`, typed array) | Bytes you read, as in Node.js |
| `WebAssembly.Module` | A module the runtime compiled, as in Cloudflare Workers |

The module is loaded once; later calls return the same promise. If loading fails, the next call tries again.

## `ConversionOptions`

```ts
interface ConversionOptions {
  headingStyle?: "atx" | "setext";
  linkStyle?: "inline" | "referenced";
  codeFence?: "`" | "~";
  bulletMarker?: "-" | "*" | "+";
  baseUrl?: string;
  excludeSelectors?: string[];
  includeSelectors?: string[];
}
```

Each option is described, with before and after, on [Options](02-options.md).

## See also

- [Use markers in a browser](../02-guides/03-use-markers-in-a-browser.md)

---

← [Troubleshooting](../02-guides/08-troubleshooting.md) · [Index](../README.md) · [Options](02-options.md) →
