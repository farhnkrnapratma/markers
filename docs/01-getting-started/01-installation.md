# Installation

## npm

```sh
npm install @farhnkrnapratma/markers   # or: bun add, pnpm add
```

- **Node.js and Bun** load a prebuilt native addon, installed as an optional dependency for your platform. Nothing is compiled on install.
- **Browsers and Workers** load WebAssembly (610 KB gzip) through the package's `browser` export condition, or on demand from `/lazy` ([Browsers and Workers](../02-guides/03-browsers-and-workers.md)).

| OS | Architectures |
| --- | --- |
| Linux | x64 and arm64 (glibc and musl), armv7, ppc64le, s390x, riscv64 |
| macOS | arm64, x64 |
| Windows | x64, arm64, ia32 |

The package includes TypeScript types.

## Rust

```sh
cargo add markers
```

## Versions

markers is an alpha, and the API may change before 1.0, so pin an exact version. The npm package was called `markers` before 1.0.0-alpha4; it is now `@farhnkrnapratma/markers`, and versions restarted at 0.1.0-alpha.5.
