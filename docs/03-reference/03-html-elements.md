# HTML elements

How each HTML element converts. Every row is real `convert` output with the default options.

## Prerequisites

- None to read the table. To run a row yourself, install markers ([Installation](../01-getting-started/01-installation.md)) and call `convert` as in [Convert your first page](../01-getting-started/02-convert-your-first-page.md).

## Blocks

| Element | HTML | Markdown |
| --- | --- | --- |
| `<h1>`…`<h6>` | `<h2>Section</h2>` | `## Section` |
| `<p>` | `<p>One</p><p>Two</p>` | <pre>One<br><br>Two</pre> |
| `<br>` | `<p>line one<br>line two</p>` | <pre>line one&#92;<br>line two</pre> |
| `<hr>` | `<p>a</p><hr><p>b</p>` | <pre>a<br><br>---<br><br>b</pre> |
| `<blockquote>` | `<blockquote><p>Quote</p><blockquote><p>Nested</p></blockquote></blockquote>` | <pre>&gt; Quote<br>&gt;<br>&gt; &gt; Nested</pre> |
| `<ul>` | `<ul><li>a<ul><li>b</li></ul></li></ul>` | <pre>- a<br><br>  - b</pre> |
| `<ol>` | `<ol start="3"><li>c</li><li>d</li></ol>` | <pre>3. c<br>4. d</pre> |
| Task list | `<ul><li><input type="checkbox" checked> done</li><li><input type="checkbox"> todo</li></ul>` | <pre>- &#91;x&#93; done<br>- &#91; &#93; todo</pre> |
| `<pre>` | `<pre><code class="language-py">print("hi")</code></pre>` | <pre>&#96;&#96;&#96;py<br>print("hi")<br>&#96;&#96;&#96;</pre> |
| `<table>` | <pre>&lt;table&gt;&lt;thead&gt;&lt;tr&gt;&lt;th&gt;Name&lt;/th&gt;&lt;th align="right"&gt;Qty&lt;/th&gt;&lt;/tr&gt;&lt;/thead&gt;&lt;tbody&gt;&lt;tr&gt;&lt;td&gt;a&#124;b&lt;/td&gt;&lt;td&gt;2&lt;/td&gt;&lt;/tr&gt;&lt;/tbody&gt;&lt;/table&gt;</pre> | <pre>&#124; Name &#124; Qty &#124;<br>&#124; ---- &#124; --: &#124;<br>&#124; a&#92;&#124;b &#124;   2 &#124;</pre> |
| `<dl>` | `<dl><dt>Term</dt><dd>Definition</dd></dl>` | <pre>Term<br>: Definition</pre> |
| `<details>` | `<details><summary>More</summary><p>Hidden text</p></details>` | <pre>&gt; &#42;&#42;More&#42;&#42;<br>&gt;<br>&gt; Hidden text</pre> |
| `<figure>` | `<figure><img src="a.png" alt="A"><figcaption>Caption</figcaption></figure>` | <pre>!&#91;A&#93;(a.png)<br>&#42;Caption&#42;</pre> |

Tables: `align` sets the alignment row, `|` in a cell is escaped, and without `<thead>` the first row becomes the header.

## Inline

| Element | HTML | Markdown |
| --- | --- | --- |
| `<a>` | `<a href="https://example.com/" title="Site">link</a>` | `[link](https://example.com/ "Site")` |
| `<img>` | `<img src="a.png" alt="An image" title="T">` | `![An image](a.png "T")` |
| `<em>`, `<i>` | `<em>em</em> <i>i</i>` | `*em* *i*` |
| `<strong>`, `<b>` | `<strong>strong</strong> <b>b</b>` | `**strong** **b**` |
| `<del>`, `<s>`, `<strike>` | `<del>del</del> <s>s</s>` | `~~del~~ ~~s~~` |
| `<code>` | ``<code>a`b</code>`` | ``` ``a`b`` ``` |
| `<abbr>` | `<abbr title="HyperText Markup Language">HTML</abbr>` | `<abbr title="HyperText Markup Language">HTML</abbr>` |
| `<mark>`, `<sub>`, `<sup>`, `<kbd>` | `<p>Note<sup><a href="/n">1</a></sup></p>` | `Note<sup>[1](/n)</sup>` |
| `<u>` and other inline elements | `<u>underlined</u>` | `underlined` |

## Dropped

| Element | HTML | Markdown |
| --- | --- | --- |
| `<head>`, `<script>`, `<style>`, `<noscript>`, `<template>`, `<nav>`, `<svg>`, `<iframe>`, `<object>`, `<canvas>`, `<select>` | `<script>x()</script><style>p{}</style><nav>menu</nav><p>kept</p>` | `kept` |
| `<form>`, `<label>`, `<button>`, `<textarea>`, `<div>`, `<span>`, `<section>`, … (content kept, markup dropped) | `<form><label>Name</label><button>Send</button></form>` | `Name Send` |
| `<picture>` (its `<img>` is kept) | `<picture><source srcset="a.webp"><img src="a.png" alt="A"></picture>` | `![A](a.png)` |

The first group is dropped with its content unless an include selector matches ([`includeSelectors`](02-options.md#includeselectors)). `<video>`, `<audio>`, comments and `<input>` outside task lists are dropped too.

Form controls (`<label>`, `<button>`, `<textarea>`, `<output>`, and `<option>` in an included `<select>`) are drawn by browsers as separate boxes, so a space separates their text from the text next to them, unless punctuation follows.

## Text

| Rule | HTML | Markdown |
| --- | --- | --- |
| Whitespace collapses outside `<pre>`; ends are trimmed | <pre>&lt;p&gt;  lots   of<br><br> spaces  &lt;/p&gt;</pre> | `lots of spaces` |
| Entities are decoded | `<p>&amp; &copy; a&nbsp;b</p>` | `& © a b` |
| Ordinary punctuation is left alone | `<p>snake_case, a*b, 5 * 3 and C:\path</p>` | `snake_case, a*b, 5 * 3 and C:\path` |
| A `#` that would start a heading is escaped | `<p># not a heading</p>` | `\# not a heading` |
| A number that would start a list is escaped | `<p>1. not a list</p>` | `1\. not a list` |
| A pair of `*` that would make emphasis is escaped | `<p>*not emphasis*</p>` | `\*not emphasis\*` |
| Brackets are always escaped | `<p>[not a link](x)</p>` | `\[not a link\](x)` |

Why and how: [Text escaping](../04-explanation/02-text-escaping.md).

## See also

- [Options](02-options.md)

---

← [Options](02-options.md) · [Index](../README.md) · [Rust API](04-rust-api.md) →
