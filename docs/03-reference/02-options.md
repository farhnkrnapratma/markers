# Options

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

`"setext"` underlines level 1 and 2 headings; deeper levels stay ATX, because setext has no form for them.

```html
<h1>One</h1><h2>Two</h2><h3>Three</h3>
```

| `"atx"` | `"setext"` |
| --- | --- |
| <pre># One<br><br>## Two<br><br>### Three</pre> | <pre>One<br>===<br><br>Two<br>---<br><br>### Three</pre> |

## `linkStyle`

`"referenced"` writes links as `[text][n]` and lists the URLs at the end, numbered in order of first use. Links to the same URL share one number, with the first link's title. Images stay inline.

```html
<p><a href="https://a.example" title="T">A</a> and <a href="https://b.example">B</a>
and <a href="https://a.example" title="T">A again</a></p>
```

`"inline"`:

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

The fence character for code blocks. The fence is made longer than any run of the same character inside the code, so the block never closes early.

```html
<pre><code class="language-js">let a = 1;</code></pre>
```

| `` "`" `` | `"~"` |
| --- | --- |
| <pre>&#96;&#96;&#96;js<br>let a = 1;<br>&#96;&#96;&#96;</pre> | <pre>~~~js<br>let a = 1;<br>~~~</pre> |

The language comes from a `language-*` or `lang-*` class on the `<code>` or the `<pre>`.

## `bulletMarker`

The marker for unordered lists. Ordered lists keep their numbers and honour `start`.

```html
<ul><li>a</li><li>b</li></ul><ol start="3"><li>x</li></ol>
```

| `"-"` | `"*"` |
| --- | --- |
| <pre>- a<br>- b<br><br>3. x</pre> | <pre>* a<br>* b<br><br>3. x</pre> |

## `baseUrl`

Relative link and image URLs are resolved against it as browsers do (RFC 3986), including `.` and `..`. Absolute URLs are left alone; protocol-relative `//host` URLs take the base's scheme. It must be an absolute URL, or the conversion throws.

```html
<a href="/docs">docs</a> <img src="logo.png" alt="logo">
```

| No `baseUrl` | `baseUrl: "https://example.com/blog/"` |
| --- | --- |
| `[docs](/docs) ![logo](logo.png)` | `[docs](https://example.com/docs) ![logo](https://example.com/blog/logo.png)` |

## `excludeSelectors`

Elements that match are dropped with everything inside them, on top of the built-in drops (`<nav>`, `<script>`, …).

```html
<main><h1>Title</h1><div class="ads">Buy</div></main><footer>(c)</footer>
```

| None | `["footer", ".ads"]` |
| --- | --- |
| <pre># Title<br><br>Buy<br><br>(c)</pre> | <pre># Title</pre> |

## `includeSelectors`

Elements that match are kept even when an exclude selector or a built-in drop matches them. A match inside a dropped element is kept as its own block while the rest of that element stays dropped ([Choosing selectors](../02-guides/02-choosing-selectors.md#including)).

```html
<nav><a href="/">Home</a></nav><h1>Title</h1>
```

| None | `["nav"]` |
| --- | --- |
| <pre># Title</pre> | <pre>&#91;Home&#93;(/)<br><br># Title</pre> |
