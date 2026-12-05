//! The content of `<pre>` and `<code>` elements, where `canonifyURLs` and `relativeURLs`
//! rewrite nothing: a URL there is part of a code example, shown as written.

use std::ops::Range;

use memchr::memmem;

use super::Quoting;

/// The elements whose content is code.
const ELEMENTS: [&[u8]; 2] = [b"pre", b"code"];

impl Quoting {
    /// `<` and `>` as the output spells them: escaped in XML (a feed's HTML).
    fn angles(self) -> [&'static [u8]; 2] {
        match self {
            Self::Html => [b"<", b">"],
            Self::Xml => [b"&lt;", b"&gt;"],
        }
    }
}

/// The content of the first code element whose start tag begins at or after `from`: from the
/// end of its start tag (whose attributes are not code) to the start of its end tag, or to
/// the end of `input` when it is not closed.
pub(super) fn next(input: &[u8], from: usize, quoting: Quoting) -> Option<Range<usize>> {
    let [lt, gt] = quoting.angles();
    let mut pos = from;
    loop {
        let name_at = pos + memmem::find(&input[pos..], lt)? + lt.len();
        pos = name_at;
        let Some(name) = ELEMENTS
            .into_iter()
            .find(|name| tag_name(&input[name_at..], name, gt))
        else {
            continue;
        };
        let attrs = name_at + name.len();
        let content =
            memmem::find(&input[attrs..], gt).map_or(input.len(), |e| attrs + e + gt.len());
        let end = end_tag(input, content, name, quoting).unwrap_or(input.len());
        return Some(content..end);
    }
}

/// Whether `s` starts with the tag name `name` (any case), ended by white space, `/` or `gt`.
fn tag_name(s: &[u8], name: &[u8], gt: &[u8]) -> bool {
    s.get(..name.len())
        .is_some_and(|n| n.eq_ignore_ascii_case(name))
        && s.get(name.len()).is_some_and(|&b| {
            b.is_ascii_whitespace() || b == b'/' || s[name.len()..].starts_with(gt)
        })
}

/// Where the end tag of `name` starts, searching from `from`.
fn end_tag(input: &[u8], from: usize, name: &[u8], quoting: Quoting) -> Option<usize> {
    let [lt, gt] = quoting.angles();
    let mut pos = from;
    loop {
        let at = pos + memmem::find(&input[pos..], lt)?;
        pos = at + lt.len();
        if input[pos..].starts_with(b"/") && tag_name(&input[pos + 1..], name, gt) {
            return Some(at);
        }
    }
}
