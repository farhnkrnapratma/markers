# Use the Rust crate

Configure conversions in Rust, handle errors, and convert many pages at once. Use this after [Convert your first page in Rust](../01-getting-started/03-convert-your-first-page-in-rust.md).

## Prerequisites

- The `markers` crate in your `Cargo.toml` ([Installation](../01-getting-started/01-installation.md#rust)).

## Set every option with the builder

`ConversionOptions::new()` starts from the defaults. Each builder method sets one field and returns the options, so calls chain:

```rust
use markers::{ConversionOptions, HeadingStyle, LinkStyle};

fn main() -> Result<(), String> {
    let html = r#"<nav><a href="/">Home</a></nav>
<h1>Guide</h1>
<ul><li>See <a href="/a">A</a></li><li>and <a href="/a">A again</a></li></ul>
<pre><code class="language-sh">echo hi</code></pre>
<footer>(c)</footer>"#;

    let options = ConversionOptions::new()
        .heading_style(HeadingStyle::Setext)
        .link_style(LinkStyle::Referenced)
        .code_fence('~')
        .bullet_marker('*')
        .base_url(Some("https://example.com/".to_string()))
        .exclude_selectors(vec!["footer".to_string()])
        .include_selectors(vec!["nav".to_string()]);
    println!("{}", markers::convert_with_options(html, &options)?);
    Ok(())
}
```

Output:

```md
[Home][1]

Guide
=====

* See [A][2]
* and [A again][2]

~~~sh
echo hi
~~~

[1]: https://example.com/
[2]: https://example.com/a
```

- `code_fence` and `bullet_marker` are `char`s and are **not** checked in Rust: pass `` '`' `` or `'~'`, and `'-'`, `'*'` or `'+'`. The JavaScript bindings reject anything else.
- `base_url` is an `Option<String>`; `None` leaves URLs as written.

## Use struct syntax

The fields are public, so you can also write the options as a struct over the defaults. The error case shows what `convert_with_options` returns for an invalid selector:

```rust
use markers::{ConversionOptions, LinkStyle};

fn main() {
    let options = ConversionOptions {
        link_style: LinkStyle::Referenced,
        ..ConversionOptions::default()
    };
    let markdown = markers::convert_with_options(r#"<a href="https://example.com/">site</a>"#, &options);
    println!("{markdown:?}");

    let invalid = ConversionOptions::new().exclude_selectors(vec!["p[".to_string()]);
    println!("{:?}", markers::convert_with_options("<p>x</p>", &invalid));
}
```

Output:

```text
Ok("[site][1]\n\n[1]: https://example.com/")
Err("invalid exclude selector \"p[\": Unexpected EOL")
```

## Convert on several threads

Conversion is synchronous and conversions share no state. `ConversionOptions` is `Clone`, so give each thread its own copy:

```rust
use markers::ConversionOptions;
use std::thread;

fn main() {
    let options = ConversionOptions::new().base_url(Some("https://example.com/".to_string()));
    let pages = ["<h1>One</h1>", "<h1>Two</h1>", r#"<a href="/three">Three</a>"#];

    let handles: Vec<_> = pages
        .into_iter()
        .map(|page| {
            let options = options.clone();
            thread::spawn(move || markers::convert_with_options(page, &options).unwrap())
        })
        .collect();
    for handle in handles {
        println!("{}", handle.join().unwrap());
    }
}
```

Output:

```md
# One
# Two
[Three](https://example.com/three)
```

## Troubleshooting

- **`Err("invalid exclude selector …")`:** the selector is not valid CSS; the message names it ([Errors and limits](../03-reference/05-errors-and-limits.md)).
- **Strange fences or bullets:** an unsupported `code_fence` or `bullet_marker` character is used as given. Use one of the values above.

## See also

- [Rust API](../03-reference/04-rust-api.md) and [docs.rs/markers](https://docs.rs/markers)

---

← [Use the WebAssembly build in Node.js](05-use-the-webassembly-build-in-nodejs.md) · [Index](../README.md) · [Handle untrusted HTML](07-handle-untrusted-html.md) →
