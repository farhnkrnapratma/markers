# How conversion works

What happens between the HTML you pass in and the Markdown you get back, and why it is done this way.

## Prerequisites

- None to read this page. It helps to have converted one page first ([Convert your first page](../01-getting-started/02-convert-your-first-page.md)).

## The pipeline

Every conversion runs the same steps (`src/pipeline/`):

1. **Check the options.** Selectors are compiled and `baseUrl` is validated first. An invalid option fails here, before any work, which is why conversion of the HTML itself can never fail.
2. **Guard against hostile nesting.** If the input nests more than 5,000 elements deep, its tags are stripped and the text is converted instead, so a crafted page cannot exhaust the stack.
3. **Parse.** The HTML is parsed into a tree with [scraper](https://crates.io/crates/scraper) (html5ever), the same algorithm browsers use, so broken markup is repaired the way a browser would repair it.
4. **Annotate.** One pass over the tree marks what to keep and what to drop: the built-in drops, your `excludeSelectors`, and the `includeSelectors` that override them.
5. **Render.** A second pass walks the kept elements. Each element type has a handler (`src/handlers/`) that writes its Markdown: headings, lists, tables, links and so on.
6. **Clean up.** Blank lines are normalized and, with `linkStyle: "referenced"`, the reference list is appended.

## Why drop elements by default

markers is built to turn web pages into text for language models. `<script>`, `<style>`, `<svg>`, `<nav>` and similar elements hold no readable content, and leaving them in costs tokens and adds noise. Dropping them by default gives a useful result without options; `includeSelectors` brings back any of them when you need it.

## Why selectors are checked first

Checking selectors before parsing means an error is reported once, with the selector named, and never halfway through a page. It also makes `convert` predictable: for valid options, every input converts.

## One core, three packagings

The converter is one Rust library. The npm package wraps it twice: as a native addon built with [napi-rs](https://napi.rs) for Node.js and Bun, and as WebAssembly built with wasm-bindgen for browsers and Workers. Both call the same code, so the output is the same everywhere.

## See also

- [Text escaping](02-text-escaping.md)
- [HTML elements](../03-reference/03-html-elements.md)

---

← [Errors and limits](../03-reference/05-errors-and-limits.md) · [Index](../README.md) · [Text escaping](02-text-escaping.md) →
