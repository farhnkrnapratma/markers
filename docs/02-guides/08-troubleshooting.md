# Troubleshooting

Problems you are likely to hit, and how to fix them. Each heading is the symptom.

## Prerequisites

- markers installed ([Installation](../01-getting-started/01-installation.md)), and the guide for the build you use: Node.js, browser, Workers or Rust ([Guides](../README.md#guides)).

## Navigation or footers are in the output

Only `<nav>` is dropped by default. Add the page's chrome to `excludeSelectors`, for example `["header", "footer", "aside", "[role=banner]"]` ([Choose selectors](02-choose-selectors.md)).

## Content is missing

- It is inside a built-in drop (`<nav>`, `<noscript>`, `<template>`, …) or matches an exclude selector. Add an include selector for it, or narrow the exclude selector.
- The page builds its content with JavaScript. Convert the HTML after it has rendered, for example from a headless browser.

## Relative links stay relative

Pass `baseUrl`, an absolute URL set to the page's final address after redirects ([Convert a web page for an LLM](01-convert-a-web-page-for-an-llm.md#how-relative-urls-are-resolved)).

## `Cannot read properties of undefined (reading '__wbindgen_free')`

`convert` from `/lazy` ran before the module loaded. `await load()` first, or use `convertAsync` ([Use the WebAssembly build in Node.js](05-use-the-webassembly-build-in-nodejs.md#troubleshooting)).

## `invalid … selector` or `unsupported … selector`

The selector is not valid CSS, or it uses a pseudo-class that needs a live page, such as `:hover` ([Errors and limits](../03-reference/05-errors-and-limits.md)).

## `Cannot find native binding`

The prebuilt addon for your platform is missing, usually because optional dependencies were skipped. Reinstall without `--omit=optional`, or use the [WebAssembly build](05-use-the-webassembly-build-in-nodejs.md).

## The output looks different from what I expected

Check [Limitations](../04-explanation/03-limitations.md): a few constructs convert differently from what you might expect.

## See also

- [Errors and limits](../03-reference/05-errors-and-limits.md)

---

← [Handle untrusted HTML](07-handle-untrusted-html.md) · [Index](../README.md) · [JavaScript API](../03-reference/01-javascript-api.md) →
