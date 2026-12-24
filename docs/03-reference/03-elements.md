# HTML elements

Every example below is the output of `convert` with the default options.

## Blocks

| HTML | Markdown |
| --- | --- |
| `<h1>`…`<h6>` | `#`…`######` headings ([`headingStyle`](02-options.md#headingstyle)) |
| `<p>` | A paragraph, separated by a blank line |
| `<br>` | A hard line break: `\` at the end of the line |
| `<hr>` | `---` |
| `<blockquote>` | `> ` lines; nested quotes become `> > ` |
| `<ul>`, `<ol>` | `- ` or `1. ` items; nested lists are indented; `<ol start>` is honoured ([`bulletMarker`](02-options.md#bulletmarker)) |
| `<li>` with `<input type="checkbox">` | A task item: `- [x] done`, `- [ ] todo` |
| `<pre>` | A fenced code block, with the language from a `language-*` or `lang-*` class ([`codeFence`](02-options.md#codefence)) |
| `<table>` | A GFM table with padded columns; `align` sets the alignment row (`--:`), `|` in cells is escaped; without `<thead>`, the first row is the header |
| `<dl>`, `<dt>`, `<dd>` | `Term` on one line, `: Definition` on the next |
| `<details>`, `<summary>` | A blockquote whose first line is the summary in bold: `> **More**` |
| `<figure>`, `<figcaption>` | The figure's image, then the caption in italics: `![A](a.png)` and `*Caption*`. A figure without an image keeps its content and caption as plain blocks |

## Inline

| HTML | Markdown |
| --- | --- |
| `<a href>` | `[text](url "title")`, or a reference ([`linkStyle`](02-options.md#linkstyle)); unsafe URLs keep only the text |
| `<img>` | `![alt](src "title")`; unsafe URLs drop the image |
| `<em>`, `<i>` | `*text*` |
| `<strong>`, `<b>` | `**text**` |
| `<del>`, `<s>`, `<strike>` | `~~text~~` |
| `<code>` | `` `code` ``, with a longer delimiter when the code holds backticks: ``` ``a`b`` ``` |
| `<abbr title>` | Kept as HTML: `<abbr title="HyperText Markup Language">HTML</abbr>` |
| `<mark>`, `<sub>`, `<sup>`, `<kbd>` | Kept as HTML around the converted content: `<sup>[1](/n)</sup>` |
| `<u>` and other inline elements | Their content, without markup |

## Dropped

| HTML | Result |
| --- | --- |
| `<head>`, `<script>`, `<style>`, `<noscript>`, `<template>`, `<nav>`, `<svg>`, `<iframe>`, `<object>`, `<canvas>`, `<select>` | Dropped with their content, unless an include selector matches ([`includeSelectors`](02-options.md#includeselectors)) |
| `<video>`, `<audio>`, `<input>` (outside task lists), comments | Dropped |
| `<picture>` | Its `<img>` |
| `<form>`, `<label>`, `<button>`, `<textarea>`, `<div>`, `<span>`, `<section>`, … | Their content, without markup |

## Text

- Whitespace collapses to single spaces outside `<pre>`, and leading and trailing whitespace is trimmed.
- Entities are decoded: `&amp;` becomes `&`, `&copy;` becomes `©`, `&nbsp;` becomes a space.
- Punctuation is escaped only where it would change the Markdown, so the text stays clean:
  - always `[`, `]`, `` ` `` and `~`, a `<` that would start a tag, a `\` before punctuation, and an `&` that would start an entity;
  - at the start of a line, a heading `#`, a `>`, a bullet `-`/`+`/`*` followed by a space, a number followed by `.` or `)` and a space, and a line of `---`, `***`, `___` or `=`;
  - `*` and `_` only when the text has two of them that could pair up as emphasis. `snake_case`, `a*b` and `5 * 3` are left alone.
