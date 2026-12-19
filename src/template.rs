//! Compile a literal HTML fragment. The output is one expression like any other
//! library call. Never evaluate substitutions as source or reparse rendered text.
use crate::template_tag::{self, Tag};
use std::fmt::Write;

pub(crate) struct Template {
    pub rust: String,
    pub loops: bool,
}

#[derive(PartialEq)]
enum Block<'a> {
    Element(&'a str),
    If,
    Else,
    For(&'a str),
}

fn name(value: &str) -> Result<&str, &'static str> {
    if !value.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        || !value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_')
        || crate::frontend::reserved(value)
    {
        return Err("expected a variable name, like {{ shop }}");
    }
    Ok(value)
}

// Keep static text and tags together in one append. A decoded literal always
// goes back through Rust's string quoting before it reaches generated source.
fn literal(rust: &mut String, text: &str) {
    if !text.is_empty() {
        write!(rust, "blasto_template_add(&mut blasto_html, {text:?});").unwrap();
    }
}

pub(crate) fn compile(source: &str) -> Result<Template, &'static str> {
    let mut rust = String::from("{ let mut blasto_html = String::new();");
    let mut loops = false;
    let mut blocks = Vec::new();
    let mut markers = 0;
    let mut rest = source;
    let mut text = rest;
    while let Some(i) = rest.find(['<', '{', '}', '%']) {
        rest = &rest[i..];
        if rest.starts_with('<') {
            let end = rest.find('>').ok_or("unfinished HTML tag")? + 1;
            match template_tag::parse(&rest[..end])? {
                Tag::Open(tag) => blocks.push(Block::Element(tag)),
                Tag::Close(tag) => {
                    if blocks.pop() != Some(Block::Element(tag)) {
                        return Err("match opening and closing tags within each template block");
                    }
                }
                Tag::Void => {}
            }
            rest = &rest[end..];
        } else if rest.starts_with("{{") || rest.starts_with("{%") {
            markers += 1;
            if markers > 256 {
                return Err("a template supports at most 256 markers");
            }
            literal(&mut rust, &text[..text.len() - rest.len()]);
            if let Some(after) = rest.strip_prefix("{{") {
                let (value, tail) = after.split_once("}}").ok_or("expected }} after the name")?;
                let value = name(value.trim())?;
                write!(rust, "blasto_template_value(&mut blasto_html, &v_{value});").unwrap();
                rest = tail;
            } else {
                let (directive, tail) = rest[2..]
                    .split_once("%}")
                    .ok_or("expected %} after the directive")?;
                match directive.split_whitespace().collect::<Vec<_>>().as_slice() {
                    ["if", condition] => {
                        let condition = name(condition)?;
                        // List items are borrowed. Avoid cloning long strings in a loop.
                        let deref = if blocks.contains(&Block::For(condition)) { "*" } else { "" };
                        write!(rust, "if {deref}v_{condition} {{").unwrap();
                        blocks.push(Block::If);
                    }
                    ["else"] if blocks.last() == Some(&Block::If) => {
                        blocks.pop();
                        blocks.push(Block::Else);
                        rust.push_str("} else {");
                    }
                    ["endif"] if matches!(blocks.last(), Some(Block::If | Block::Else)) => {
                        blocks.pop();
                        rust.push('}');
                    }
                    ["for", item, "in", list] => {
                        let item = name(item)?;
                        let list = name(list)?;
                        write!(rust, "for v_{item} in blasto_template_items(v_{list}) {{").unwrap();
                        loops = true;
                        blocks.push(Block::For(item));
                    }
                    ["endfor"] if matches!(blocks.last(), Some(Block::For(_))) => {
                        blocks.pop();
                        rust.push('}');
                    }
                    _ => return Err("unknown or misplaced template directive, check if/else/endif and for/endfor"),
                }
                rest = tail;
            }
            text = rest;
        } else if rest.starts_with("}}") || rest.starts_with("%}") {
            return Err("unexpected closing template marker");
        } else {
            rest = &rest[1..];
        }
        if blocks.len() > 16 {
            return Err("HTML tags and template blocks may nest at most 16 levels");
        }
    }
    if !blocks.is_empty() {
        return Err("missing closing HTML tag, endif or endfor");
    }
    literal(&mut rust, text);
    rust.push_str("blasto_html }");
    Ok(Template { rust, loops })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_and_branches_must_balance_together() {
        for bad in [
            "<p>{% if open %}</p>{% endif %}",
            "{% if open %}<b>{% else %}</b>{% endif %}",
            "{% if open %}{% else %}{% else %}{% endif %}",
            "{% for item in names %}<div>{% endfor %}</div>",
            "{{ if }}",
            "{{ user.name }}",
            "{{ shop | raw }}",
            "{% endif %}",
            "{% if true %}Hello",
            "Hello }}",
        ] {
            assert!(compile(bad).is_err(), "{bad}");
        }
        assert!(compile(&"{{a}}".repeat(257)).is_err());
        assert!(compile(&format!("{}{}", "<b>".repeat(17), "</b>".repeat(17))).is_err());
        assert!(compile("<p>50% off {% if sale %}<b>{{ price }}</b>{% endif %}</p>").is_ok());
    }
}
