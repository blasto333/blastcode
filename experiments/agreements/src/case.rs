//! Validate the entire reviewed case before emitting any source, including
//! options a proposer never chooses. Preserve ID order for stable selectors.
use crate::parser::Policy;
use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use std::collections::HashSet;
use std::fmt;

const MAX_BYTES: usize = 1_048_576;
const MAX_OPTIONS: usize = 1_000;
const MAX_FIELDS: usize = 16; // Blasto's interface limit

#[derive(Debug)]
pub struct Case {
    pub facts: Vec<String>,
    pub options: Vec<(String, Vec<String>)>,
}

// Deserializing directly into a map would silently take the last value of
// a repeated key. Compare decoded keys so "a" and "\u0061" are duplicates.
struct Object<T, const LIMIT: usize>(Vec<(String, T)>);

impl<'de, T: Deserialize<'de>, const LIMIT: usize> Deserialize<'de> for Object<T, LIMIT> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Entries<T, const N: usize>(std::marker::PhantomData<T>);

        impl<'de, T: Deserialize<'de>, const N: usize> Visitor<'de> for Entries<T, N> {
            type Value = Object<T, N>;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "an object with at most {N} unique keys")
            }

            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
                let mut seen = HashSet::new();
                let mut entries = Vec::new();
                while let Some(key) = map.next_key::<String>()? {
                    if entries.len() == N {
                        return Err(de::Error::custom("too many entries"));
                    }
                    if !seen.insert(key.clone()) {
                        return Err(de::Error::custom("duplicate key"));
                    }
                    entries.push((key, map.next_value()?));
                }
                Ok(Object(entries))
            }
        }

        d.deserialize_map(Entries::<T, LIMIT>(std::marker::PhantomData))
    }
}

type Record = Object<Value, MAX_FIELDS>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    facts: Record,
    options: Object<Record, MAX_OPTIONS>,
}

// Use ordinary quoted strings, never template strings. JSON's other control
// escapes (e.g. \b and \u0000) are not part of the Blasto string grammar.
pub fn quote(text: &str) -> Result<String, String> {
    if text
        .chars()
        .any(|c| c.is_control() && !matches!(c, '\t' | '\r' | '\n'))
    {
        return Err("text contains an unsupported control character".into());
    }
    serde_json::to_string(text).map_err(|_| "cannot quote text".into())
}

fn literals(
    record: Record,
    schema: &[(String, String)],
    label: &str,
) -> Result<Vec<String>, String> {
    if record.0.len() != schema.len() {
        return Err(format!("{label} must have exactly the declared fields"));
    }
    schema
        .iter()
        .map(|(name, ty)| {
            let (_, value) = record
                .0
                .iter()
                .find(|(key, _)| key == name)
                .ok_or_else(|| format!("{label} needs field {name}"))?;
            match ty.as_str() {
                "i64" => value.as_i64().map(|v| v.to_string()),
                "boolean" => value.as_bool().map(|v| v.to_string()),
                "string" => value.as_str().map(quote).transpose()?,
                _ => None,
            }
            .ok_or_else(|| format!("{label}.{name} must be {ty}"))
        })
        .collect()
}

pub fn parse(source: &str, policy: &Policy) -> Result<Case, String> {
    if source.len() > MAX_BYTES {
        return Err("case exceeds 1 MiB".into());
    }
    // Struct deserialization alone would also accept a two-element array.
    if !source.trim_start().starts_with('{') {
        return Err("case must be an object with facts and options".into());
    }
    let input: Input = serde_json::from_str(source).map_err(|err| {
        format!("invalid case at line {}, column {}. Use facts and options with unique fields and at most {MAX_OPTIONS} options", err.line(), err.column())
    })?;
    if input.options.0.is_empty() {
        return Err("provide at least one option".into());
    }
    let facts = literals(input.facts, &policy.facts, "facts")?;
    let mut options = Vec::with_capacity(input.options.0.len());
    for (id, record) in input.options.0 {
        if id.len() > 64
            || !id.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
            || !id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
        {
            return Err(
                "option IDs start with a letter and use 1 to 64 ASCII letters, digits, '-' or '_'"
                    .into(),
            );
        }
        let values = literals(record, &policy.options, &format!("options.{id}"))?;
        options.push((id, values));
    }
    Ok(Case { facts, options })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(source: &str) -> Result<Case, String> {
        let policy = crate::parser::parse(
            "policy Menu\npurpose \"Order lunch\"\nfact limit: int\nfact ready: bool\noption label: text\nrequire fits: fact.ready",
        ).unwrap();
        parse(source, &policy)
    }

    const GOOD: &str = r#"{"facts":{"ready":true,"limit":3},"options":{"z-1":{"label":"Tea"},"a_b":{"label":"Soup"}}}"#;

    #[test]
    fn declaration_order_and_input_order_are_stable() {
        let case = check(GOOD).unwrap();
        assert_eq!(case.facts, ["3", "true"]);
        assert_eq!(
            case.options,
            [
                ("z-1".into(), vec!["\"Tea\"".into()]),
                ("a_b".into(), vec!["\"Soup\"".into()])
            ]
        );
        for n in [i64::MIN, i64::MAX] {
            assert_eq!(
                check(&GOOD.replace('3', &n.to_string())).unwrap().facts[0],
                n.to_string()
            );
        }
        for invalid in [
            "3.0",
            "3e0",
            "true",
            "null",
            "\"3\"",
            "9223372036854775808",
            "-9223372036854775809",
        ] {
            assert!(check(&GOOD.replace('3', invalid)).is_err());
        }
    }

    #[test]
    fn rejects_bad_shapes_duplicate_keys_and_invalid_unselected_options() {
        for (from, to) in [
            (r#""facts":"#, r#""facts":{},"facts":"#),
            (r#""ready""#, r#""ready":true,"r\u0065ady""#),
            (r#""a_b""#, r#""z-1""#),
            (r#""Soup""#, r#""Soup","label":"Tea""#),
            (r#""Soup""#, "false"),
            (r#""Soup""#, "[]"),
            (r#""Soup""#, r#""\u0000""#),
            (r#""Soup""#, r#""Soup","extra":1"#),
            (r#""label":"Soup""#, ""),
            ("limit", "price"),
            ("true", "1"),
            ("options", "other"),
            (r#""facts""#, r#""extra":1,"facts""#),
        ] {
            assert!(check(&GOOD.replace(from, to)).is_err(), "{from} -> {to}");
        }
        assert!(check(r#"[{"ready":true,"limit":3},{"z":{"label":"Tea"}}]"#).is_err());
        assert!(check(&format!("{GOOD} {{}}")).is_err());
    }

    #[test]
    fn quotes_text_as_one_non_interpolated_literal() {
        let text = "Tea\n\"}; fail(1); // \\ ${name} ☕";
        assert_eq!(
            quote(text).unwrap(),
            r#""Tea\n\"}; fail(1); // \\ ${name} ☕""#
        );
    }

    #[test]
    fn checks_ids_count_and_size_at_both_boundaries() {
        for id in ["", "1a", "x/y", "é", "a b", "a.", &"a".repeat(65)] {
            assert!(check(&GOOD.replace("a_b", id)).is_err());
        }
        assert!(check(&GOOD.replace("a_b", &"a".repeat(64))).is_ok());
        let options = |n| {
            let items = (0..n)
                .map(|i| format!(r#""a{i}":{{"label":"Tea"}}"#))
                .collect::<Vec<_>>()
                .join(",");
            format!(r#"{{"facts":{{"ready":true,"limit":3}},"options":{{{items}}}}}"#)
        };
        assert!(check(&options(0)).is_err());
        assert!(check(&options(1000)).is_ok());
        assert!(check(&options(1001)).is_err());
        let exact = format!("{GOOD}{}", " ".repeat(MAX_BYTES - GOOD.len()));
        assert!(check(&exact).is_ok());
        assert!(check(&(exact + " ")).is_err());
    }
}
