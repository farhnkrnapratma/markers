# Installation

Install markers for Node.js, Bun, browsers or Rust, and check that it works. This takes a minute.

## Prerequisites

- **JavaScript:** Node.js 14 or newer, or Bun. Guides that fetch pages need Node.js 18, for the built-in `fetch`. A browser build needs a bundler that honours the `browser` export condition (Vite, webpack, esbuild, Bun).
- **Rust:** Rust 1.85 or newer (the crate uses the 2024 edition).

markers is an alpha, and its API may change from one release to the next. Pin the exact version, as below.

## Node.js and Bun

```sh
npm install @farhnkrnapratma/markers@0.1.0-alpha.1
```

With Bun, use `bun add @farhnkrnapratma/markers@0.1.0-alpha.1`. pnpm and Yarn work the same way.

The package loads a prebuilt native addon for your platform, installed as an optional dependency. Nothing is compiled during the install.

| OS | Architectures |
| --- | --- |
| Linux (glibc) | x64, arm64 |
| macOS | arm64, x64 |
| Windows | x64, arm64 |

In browsers and Workers, the same package loads WebAssembly instead ([Use markers in a browser](../02-guides/03-use-markers-in-a-browser.md)). TypeScript types are included.

### Check the installation

Run this in the folder where you installed the package:

```sh
node -e 'const { convert } = require("@farhnkrnapratma/markers"); console.log(convert("<h1>Hello</h1>"))'
```

Output:

```text
# Hello
```

With Bun:

```sh
bun -e 'import { convert } from "@farhnkrnapratma/markers"; console.log(convert("<h1>Hello</h1>"))'
```

Output:

```text
# Hello
```

## Rust

```sh
cargo add markers@0.1.0-alpha.1
```

This adds `markers = "0.1.0-alpha.1"` to your `Cargo.toml`. The crate has no required features; its `napi` and `wasm` features only build the JavaScript bindings. [Convert your first page in Rust](03-convert-your-first-page-in-rust.md) shows a complete program.

## Troubleshooting

- **`Cannot find module '@farhnkrnapratma/markers'`:** run the check in the folder that contains `node_modules`, or install the package there.
- **`Cannot find native binding`:** the optional dependency for your platform was not installed, for example because of `--omit=optional` or a lock file made on another OS. Reinstall without that flag, or use the WebAssembly build ([Use the WebAssembly build in Node.js](../02-guides/05-use-the-webassembly-build-in-nodejs.md)).
- **`Cannot find native binding` on a platform that is not in the table**, such as Alpine Linux (musl) or 32-bit ARM: there is no native addon for it, and the package does not switch to WebAssembly by itself. Use the WebAssembly build in Node.js (same guide) or the Rust crate.

## Next steps

- [Convert your first page](02-convert-your-first-page.md) in Node.js or Bun.
- [Convert your first page in Rust](03-convert-your-first-page-in-rust.md).

---

[Index](../README.md) · [Convert your first page](02-convert-your-first-page.md) →
