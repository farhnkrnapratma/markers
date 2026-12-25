# Options

Every conversion option, with its type, default and the output it produces. All examples are real `convert` output.

## Prerequisites

- markers installed ([Installation](../01-getting-started/01-installation.md)). Options are passed to `convert` in JavaScript ([JavaScript API](01-javascript-api.md)) or as `ConversionOptions` in Rust ([Rust API](04-rust-api.md)).

| JavaScript | Rust | Values | Default |
| --- | --- | --- | --- |
| [`headingStyle`](#headingstyle) | `heading_style` | `"atx"`, `"setext"` | `"atx"` |
| [`linkStyle`](#linkstyle) | `link_style` | `"inline"`, `"referenced"` | `"inline"` |
| [`codeFence`](#codefence) | `code_fence` | `` "`" ``, `"~"` | `` "`" `` |
| [`bulletMarker`](#bulletmarker) | `bullet_marker` | `"-"`, `"*"`, `"+"` | `"-"` |
| [`baseUrl`](#baseurl) | `base_url` | An absolute URL | none |
| [`excludeSelectors`](#excludeselectors) | `exclude_selectors` | CSS selectors | none |
| [`includeSelectors`](#includeselectors) | `include_selectors` | CSS selectors | none |

## `headingStyle`

`"setext"` underlines level 1 and 2 headings. Deeper levels stay ATX, because setext has no form for them.

```html
<h1>One</h1><h2>Two</h2><h3>Three</h3>
```

| `"atx"` (default) | `"setext"` |
| --- | --- |
| <pre>&#35; One<br><br>&#35;&#35; Two<br><br>&#35;&#35;&#35; Three</pre> | <pre>One<br>===<br><br>Two<br>---<br><br>&#35;&#35;&#35; Three</pre> |

## `linkStyle`

`"referenced"` writes links as `[text][n]` and lists the URLs at the end, numbered by first use. Links to the same URL share one number and the first link's title. Images stay inline.

```html
<p><a href="https://a.example" title="T">A</a> and <a href="https://b.example">B</a> and <a href="https://a.example" title="T">A again</a></p>
```

`"inline"` (default):

```md
[A](https://a.example "T") and [B](https://b.example) and [A again](https://a.example "T")
```

`"referenced"`:

```md
[A][1] and [B][2] and [A again][1]

[1]: https://a.example "T"
[2]: https://b.example
```

## `codeFence`

The fence character for code blocks. The language comes from a `language-*` or `lang-*` class on the `<code>` or the `<pre>`.

```html
<pre><code class="language-js">let a = 1;</code></pre>
```

| `` "`" `` (default) | `"~"` |
| --- | --- |
| <pre>&#96;&#96;&#96;js<br>let a = 1;<br>&#96;&#96;&#96;</pre> | <pre>&#126;&#126;&#126;js<br>let a = 1;<br>&#126;&#126;&#126;</pre> |

The fence is made longer than any run of the same character inside the code, so the block never closes early:

| HTML | Markdown |
| --- | --- |
| <pre>&lt;pre&gt;&lt;code&gt;&#96;&#96;&#96;<br>inside<br>&#96;&#96;&#96;&lt;/code&gt;&lt;/pre&gt;</pre> | <pre>&#96;&#96;&#96;&#96;<br>&#96;&#96;&#96;<br>inside<br>&#96;&#96;&#96;<br>&#96;&#96;&#96;&#96;</pre> |

## `bulletMarker`

The marker for unordered lists. Ordered lists keep their numbers and honour `start`.

```html
<ul><li>a</li><li>b</li></ul><ol start="3"><li>x</li></ol>
```

| `"-"` (default) | `"*"` |
| --- | --- |
| <pre>- a<br>- b<br><br>3. x</pre> | <pre>&#42; a<br>&#42; b<br><br>3. x</pre> |

## `baseUrl`

Relative link and image URLs are resolved against it as browsers do (RFC 3986). Absolute URLs are left alone. It must be an absolute URL, or the conversion throws.

```html
<a href="/docs">docs</a> <img src="logo.png" alt="logo">
```

| No `baseUrl` | `baseUrl: "https://example.com/blog/"` |
| --- | --- |
| `[docs](/docs) ![logo](logo.png)` | `[docs](https://example.com/docs) ![logo](https://example.com/blog/logo.png)` |

## `excludeSelectors`

Elements that match are dropped with everything inside them, on top of the built-in drops.

```html
<main><h1>Title</h1><div class="ads">Buy</div></main><footer>(c)</footer>
```

| None | `["footer", ".ads"]` |
| --- | --- |
| <pre>&#35; Title<br><br>Buy<br><br>(c)</pre> | `# Title` |

## `includeSelectors`

Elements that match are kept even when an exclude selector or a built-in drop matches them. A match inside a dropped element is kept as its own block ([Choose selectors](../02-guides/02-choose-selectors.md#keep-one-part-of-an-excluded-region)).

```html
<nav><a href="/">Home</a></nav><h1>Title</h1>
```

| None | `["nav"]` |
| --- | --- |
| `# Title` | <pre>&#91;Home&#93;(/)<br><br>&#35; Title</pre> |

## See also

- [Errors and limits](05-errors-and-limits.md): what an invalid value throws.

---

← [JavaScript API](01-javascript-api.md) · [Index](../README.md) · [HTML elements](03-html-elements.md) →
