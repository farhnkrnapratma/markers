# JavaScript API

## Entry points

| Import | Runs on |
| --- | --- |
| `@farhnkrnapratma/markers` | Node.js and Bun: native addon. Browsers (`browser` condition): WebAssembly, loaded before your code runs |
| `@farhnkrnapratma/markers/lazy` | WebAssembly, loaded by `load()` or the first `convertAsync` |
| `@farhnkrnapratma/markers/wasm` | The `.wasm` file itself, for `load` |

## Functions

```ts
convert(html: string, options?: ConversionOptions | null): string
convertAsync(html: string, options?: ConversionOptions | null): Promise<string>
```

The `/lazy` entry adds:

```ts
load(input?: WasmSource): Promise<void>

type WasmSource = WebAssembly.Module | BufferSource | Response | Promise<Response> | URL | string;
```

`load` loads the module once; later calls return the same promise. If loading fails, the next call tries again.

## Types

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

Each option is described, with before and after, on [Options](02-options.md). `convert` throws an `Error`, and `convertAsync` rejects, for an invalid option value or selector ([Errors and limits](05-errors-and-limits.md)).
