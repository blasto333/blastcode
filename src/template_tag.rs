//! Keep templates in ordinary HTML text. Only fixed, complete tags can
//! separate text slots. The caller checks nesting across control flow.

#[derive(Debug, PartialEq)]
pub(crate) enum Tag<'a> {
    Open(&'a str),
    Close(&'a str),
    Void,
}

const ELEMENTS: &[&str] = &[
    "h1", "h2", "h3", "h4", "h5", "h6", "p", "ul", "ol", "li", "summary", "small", "pre", "b",
    "span", "div", "strong", "section", "em", "header", "footer", "main", "article", "code",
    "table", "caption", "thead", "tbody", "tfoot", "tr", "th", "td",
];
const ATTRIBUTES: &[&str] = &[
    "class",
    "id",
    "title",
    "role",
    "tabindex",
    "aria-label",
    "aria-hidden",
    "scope",
];

fn space(ch: char) -> bool {
    matches!(ch, ' ' | '\n' | '\t' | '\r')
}

pub(crate) fn parse(tag: &str) -> Result<Tag<'_>, &'static str> {
    let body = tag
        .strip_prefix('<')
        .and_then(|s| s.strip_suffix('>'))
        .ok_or("expected a complete HTML tag")?
        .trim_end_matches(space);
    if body.contains(['<', '>', '{', '}', '\0']) {
        return Err("use fixed HTML tags and put template values in the text between them");
    }
    if let Some(name) = body.strip_prefix('/') {
        return ELEMENTS
            .contains(&name)
            .then_some(Tag::Close(name))
            .ok_or("unsupported closing tag");
    }

    let (name, mut rest) = body.split_once(space).unwrap_or((body, ""));
    let kind = if matches!(name, "br" | "hr") {
        Tag::Void
    } else if ELEMENTS.contains(&name) {
        Tag::Open(name)
    } else {
        return Err("unsupported HTML template tag");
    };

    let mut seen = [false; ATTRIBUTES.len()];
    while !rest.is_empty() {
        let (key, value) = rest
            .split_once('=')
            .ok_or("expected an HTML attribute with a value")?;
        let key = key.trim_matches(space);
        let index = ATTRIBUTES
            .iter()
            .position(|&attr| attr == key)
            .ok_or("unsupported HTML template attribute")?;
        if seen[index] {
            return Err("duplicate HTML attribute");
        }
        seen[index] = true;
        let (literal, tail) = value
            .trim_start_matches(space)
            .strip_prefix('"')
            .and_then(|s| s.split_once('"'))
            .ok_or("use double quotes around each HTML attribute value")?;
        match key {
            "scope"
                if name != "th" || !matches!(literal, "row" | "col" | "rowgroup" | "colgroup") =>
            {
                return Err("use scope on th with row, col, rowgroup or colgroup");
            }
            "aria-hidden" if !matches!(literal, "true" | "false") => {
                return Err("aria-hidden must be true or false");
            }
            _ => {}
        }
        if !tail.is_empty() && !tail.starts_with(space) {
            return Err("separate HTML attributes with whitespace");
        }
        rest = tail.trim_start_matches(space);
    }
    Ok(kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_markup() {
        assert_eq!(parse("<pre tabindex=\"0\">"), Ok(Tag::Open("pre")));
        assert_eq!(
            parse("<h1\nclass=\"shop\" title = \"Tea &amp; Cake\">"),
            Ok(Tag::Open("h1"))
        );
        assert_eq!(parse("</h1>"), Ok(Tag::Close("h1")));
        assert_eq!(parse("<hr>"), Ok(Tag::Void));
    }

    #[test]
    fn reject_active_or_incomplete_markup() {
        for tag in [
            "<script>",
            "<style>",
            r#"<td scope="row">"#,
            r#"<th scope="invalid">"#,
            r#"<th scope="row" scope="col">"#,
            r#"<span aria-hidden="yes">"#,
            "<svg>",
            "<!-- x -->",
            "<a href=\"/\">",
            "<p onclick=\"go()\">",
            "<div style=\"display:none\">",
            "<{{ tag }}>",
            "<p title=\"{{ name }}\">",
            "<p {% if open %}>",
            "<p class=\"x\"id=\"y\">",
            "<p class=\"x\" class=\"y\">",
            "<p id=\"a>",
            "<p id=x>",
            "<p class='x'>",
            "<p title=\"<b>\">",
            "</p class=\"x\">",
            "< p>",
            "</br>",
            "<p/>",
            "<p",
            "<p\0>",
        ] {
            assert!(parse(tag).is_err(), "{tag}");
        }
    }
}
