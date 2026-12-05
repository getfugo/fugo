//! The Go build's recorded output as this program writes it, where the two differ by design.

/// A file of the Go build's recorded output as this program writes it: the RSS `<generator>`
/// names the program that built the feed (`build.name`), so the recorded name is replaced with
/// this program's, and Markdown text keeps its quotes ([`go_text_quotes`]). Everything else is
/// unchanged.
#[must_use]
pub fn go_output_as_built_here(text: &str) -> String {
    const OPEN: &str = "<generator>";
    const CLOSE: &str = "</generator>";
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find(OPEN) {
        let after = &rest[i + OPEN.len()..];
        let Some(j) = after.find(CLOSE) else { break };
        out.push_str(&rest[..i + OPEN.len()]);
        out.push_str(ssg_base::APP_NAME);
        rest = &after[j..];
    }
    out.push_str(rest);
    // In a feed the HTML is escaped once more: goldmark's `&quot;` is `&amp;quot;` there, and
    // the `"` this program writes is escaped as `&#34;`.
    outside_tags(
        &go_text_quotes(&out),
        ["&lt;", "&gt;"],
        "&amp;quot;",
        "&#34;",
    )
}

/// HTML the Go implementation wrote with each `&quot;` of its text content as `"`: goldmark
/// escaped a `"` of Markdown text and code, which this program writes as is. Inside a tag (an
/// attribute value) it stays; Go's templates write `&#34;`, which is left too.
#[must_use]
pub fn go_text_quotes(html: &str) -> String {
    outside_tags(html, ["<", ">"], "&quot;", "\"")
}

/// Highlighted HTML of this program with the quotes of its code as Chroma wrote them, for a
/// comparison with Chroma's recorded output (or its hash): Chroma escaped them, as Go's
/// `html.EscapeString` does, to `&#34;` and `&#39;`; this program writes them as is. Attribute
/// values (inside a tag) are left as they are.
#[must_use]
pub fn chroma_code_quotes(html: &str) -> String {
    let double = outside_tags(html, ["<", ">"], "\"", "&#34;");
    outside_tags(&double, ["<", ">"], "'", "&#39;")
}

/// `s` with `from` replaced by `to` outside the tags that `open` and `close` delimit.
fn outside_tags(s: &str, [open, close]: [&str; 2], from: &str, to: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(start) = rest.find(open) {
        out.push_str(&rest[..start].replace(from, to));
        let end = rest[start..]
            .find(close)
            .map_or(rest.len(), |e| start + e + close.len());
        out.push_str(&rest[start..end]);
        rest = &rest[end..];
    }
    out.push_str(&rest.replace(from, to));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_of_markdown_text() {
        assert_eq!(
            go_text_quotes(r#"<p title="a &quot;b&quot;">say &quot;hi&quot; &#34;x&#34;</p>"#),
            r#"<p title="a &quot;b&quot;">say "hi" &#34;x&#34;</p>"#
        );
        // A feed's escaped HTML: the escaped tag keeps its quotes, the text's are the
        // template's escape of `"`.
        assert_eq!(
            go_output_as_built_here(
                "<description>&lt;a title=&amp;quot;t&amp;quot;&gt;&amp;quot;x&amp;quot;&lt;/a&gt;</description>"
            ),
            "<description>&lt;a title=&amp;quot;t&amp;quot;&gt;&#34;x&#34;&lt;/a&gt;</description>"
        );
    }

    #[test]
    fn quotes_of_highlighted_code() {
        assert_eq!(
            chroma_code_quotes(
                r#"<code class="language-sh" data-x="it's"><span class="s">"a" 'b'</span></code>"#
            ),
            r#"<code class="language-sh" data-x="it's"><span class="s">&#34;a&#34; &#39;b&#39;</span></code>"#
        );
    }
}
