# Usage

## Platforms

The npm package ships prebuilt native addons as optional dependencies, so nothing is compiled on install:

| OS      | Architectures                                                   |
| ------- | --------------------------------------------------------------- |
| Linux   | x64 and arm64 (glibc and musl), armv7, ppc64le, s390x, riscv64 |
| macOS   | arm64, x64                                                      |
| Windows | x64, arm64, ia32                                                |

## Node.js and Bun

```js
const { convert, convertAsync } = require("@farhnkrnapratma/markers");

convert("<h1>Hello</h1>"); // "# Hello"

convert(html, {
  baseUrl: "https://example.com/blog/",
  excludeSelectors: ["footer", ".ads"],
});

await convertAsync(html); // runs off the main thread
```

## Rust

```rust
use markers::{ConversionOptions, HeadingStyle};

let markdown = markers::convert("<h1>Hello</h1>");

let options = ConversionOptions::new()
    .heading_style(HeadingStyle::Setext)
    .base_url(Some("https://example.com".to_string()))
    .exclude_selectors(vec!["nav".to_string()]);
let markdown = markers::convert_with_options(html, &options)?;
```

`convert_with_options` returns an error when an include or exclude selector is not valid CSS.

## WebAssembly

The npm package also ships a WebAssembly build with the same `convert` and `convertAsync` functions. Bundlers pick it for browsers through the package's `browser` export, which loads the module before your code runs. To load it on demand instead, import from `@farhnkrnapratma/markers/lazy`:

```js
import { convertAsync, load } from "@farhnkrnapratma/markers/lazy";

await convertAsync("<h1>Hello</h1>"); // loads the module on first use
```

`load(source)` accepts what the module should be loaded from: a URL, a `Response`, the bytes, or a compiled `WebAssembly.Module`, for runtimes such as Cloudflare Workers that cannot fetch it by URL. The file itself is exported as `@farhnkrnapratma/markers/wasm`. [`examples/wasm.html`](../examples/wasm.html) shows the build in a page.
