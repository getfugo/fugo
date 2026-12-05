//! What the renderer escapes: text and code escape only `& < >`, so their quotes are written
//! as they are, with or without the typographer; attribute values escape their `"` too.

use ssg_markup::{MarkdownOptions, Typographer};

use super::acceptance::html;

fn off() -> MarkdownOptions {
    MarkdownOptions {
        typographer: None,
        ..MarkdownOptions::default()
    }
}

#[test]
fn quotes_in_text_and_code_stay() {
    let o = off();
    assert_eq!(
        html(r#""Double" and 'single' -- dash it's & a < b"#, &o),
        "<p>\"Double\" and 'single' -- dash it's &amp; a &lt; b</p>\n"
    );
    assert_eq!(
        html(
            "So I set `vfs.zfs.cache_flush_disable=\"1\"` in `/boot/loader.conf`.",
            &o
        ),
        "<p>So I set <code>vfs.zfs.cache_flush_disable=\"1\"</code> in <code>/boot/loader.conf</code>.</p>\n"
    );
    // The same with the typographer on: code is never typeset.
    assert_eq!(
        html("`a=\"1\" 'b'`", &MarkdownOptions::default()),
        "<p><code>a=\"1\" 'b'</code></p>\n"
    );
    assert_eq!(
        html("    <a href=\"x\">\n\n```\nsay \"hi\"\n```\n", &o),
        "<pre><code>&lt;a href=\"x\"&gt;\n</code></pre>\n<pre><code>say \"hi\"\n</code></pre>\n"
    );
    // A quote written as a character reference is the same character.
    assert_eq!(html("&quot;x&#34;", &o), "<p>\"x\"</p>\n");
}

#[test]
fn quotes_in_attribute_values_are_escaped() {
    let o = off();
    assert_eq!(
        html(
            r#"[a "link"](/x 'a "title"') ![an "image"](/i.png "t")"#,
            &o
        ),
        "<p><a href=\"/x\" title=\"a &quot;title&quot;\">a \"link\"</a> \
         <img src=\"/i.png\" alt=\"an &quot;image&quot;\" title=\"t\"></p>\n"
    );
    assert_eq!(html("[x](/a\"b)", &o), "<p><a href=\"/a%22b\">x</a></p>\n");
    // A typographer replacement is HTML written as is; in an image's alt its quote is
    // escaped like any other.
    let bare = MarkdownOptions {
        typographer: Some(Typographer {
            left_double_quote: "\"".to_owned(),
            right_double_quote: "\"".to_owned(),
            ..Typographer::default()
        }),
        ..MarkdownOptions::default()
    };
    assert_eq!(
        html(r#"![say "hi"](/i.png) say "hi""#, &bare),
        "<p><img src=\"/i.png\" alt=\"say &quot;hi&quot;\"> say \"hi\"</p>\n"
    );
}
