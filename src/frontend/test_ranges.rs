//! A rule becomes ordinary, concrete tests before the harness is built.
//! The same cases reach tests, coverage, documentation and repair checks.
use super::{ident_start, rust_helper, Mode, Parsed, Parser, TestCase, Translation};

pub(super) const CASE_BUDGET: usize = 256;
const MAX_BODY_BYTES: usize = 512;

enum TestValue<'a> {
    Variable,
    Literal(&'a str),
    Text { source: &'a str, rust: String },
}

impl TestValue<'_> {
    // Reports need the original Blasto spelling, even when the harness
    // needs different escapes or an owned String.
    fn expand<'a>(&'a self, value: &'a str) -> (&'a str, &'a str) {
        match self {
            Self::Variable => (value, value),
            Self::Literal(s) => (s, s),
            Self::Text { source, rust } => (source, rust),
        }
    }
}

impl<'a> Parser<'a> {
    // Preserve calls to a helper named `for`, including `for.total(...)`.
    pub(super) fn starts_test_range(&self) -> bool {
        let mut probe = self.look_ahead();
        probe.take("for") && probe.rest.starts_with(ident_start)
    }

    fn test_number(&mut self) -> Parsed<u64> {
        let digits = self.consume_while(|c| c.is_ascii_digit());
        match digits.parse() {
            Ok(n) => Ok(n),
            Err(_) => self.error("use a nonnegative whole number that fits in u64"),
        }
    }

    fn test_value(&mut self, variable: &str) -> Parsed<TestValue<'a>> {
        if self.take(variable) {
            return Ok(TestValue::Variable);
        }
        let start = self.offset();
        if self.rest.starts_with('"') {
            if self.rest.starts_with("\"\"\"") {
                return self.error("use quoted text instead of a block string in a test range");
            }
            // Parse only the literal, without postfix operations or expressions.
            let rust = self.primary(0)?;
            return Ok(TestValue::Text {
                source: &self.source[start..self.token_end],
                rust,
            });
        }
        if !self.take("true") && !self.take("false") {
            self.test_number()?;
        }
        Ok(TestValue::Literal(&self.source[start..self.token_end]))
    }

    pub(super) fn test_range(
        &mut self,
        line: usize,
        remaining: &mut usize,
        output: &mut Translation,
        comparisons: &mut Vec<(String, String)>,
        doc_tests: bool,
    ) -> Parsed<()> {
        self.expect("for")?;
        let variable = self.name()?;
        self.expect("in")?;
        // The exclusive stop can be one past u64::MAX. Keep the original
        // bound checks on both literals and widen before adding one.
        let start = u128::from(self.test_number()?);
        let inclusive = self.take("..=");
        if !inclusive {
            self.expect("..")?;
        }
        let end = u128::from(self.test_number()?) + u128::from(inclusive);
        if end <= start {
            return self.error("a test range needs at least one case, as in 0..3");
        }
        if end - start > *remaining as u128 {
            return self.error("test ranges can make at most 256 cases in one file");
        }
        *remaining -= (end - start) as usize;
        self.expect("{")?;
        let body_start = self.offset();
        let mut helper = self.name()?;
        if self.rest.starts_with('.') {
            if crate::builtins::is_namespace(helper) {
                return self.error("call a helper from this file in a test range");
            }
            helper = self.qualified_helper(helper)?;
        }
        self.expect("(")?;
        let mut args = Vec::new();
        loop {
            args.push(self.test_value(variable)?);
            if self.token_end - body_start > MAX_BODY_BYTES {
                return self.error("keep the test range comparison within 512 bytes");
            }
            if self.take(")") {
                break;
            }
            self.expect(",")?;
        }
        if !args.iter().any(|arg| matches!(arg, TestValue::Variable)) {
            return self.error("use the test range variable in at least one argument");
        }
        self.expect("==")?;
        let answer = self.test_value(variable)?;
        if self.token_end - body_start > MAX_BODY_BYTES {
            return self.error("keep the test range comparison within 512 bytes");
        }
        self.take(";");
        self.expect("}")?;
        self.take(";");
        if doc_tests {
            return Ok(());
        }

        let rust = rust_helper(helper);
        for n in start..end {
            let value = n.to_string();
            let (inputs, rust_inputs): (Vec<_>, Vec<_>) =
                args.iter().map(|arg| arg.expand(&value)).unzip();
            let (want, rust_want) = answer.expand(&value);
            output.tests.push(TestCase {
                line,
                expr: format!("{helper}({})", inputs.join(", ")),
                want: want.to_owned(),
                calls: if self.mode == Mode::Documentation {
                    vec![helper.to_owned()]
                } else {
                    Vec::new()
                },
            });
            comparisons.push((
                format!("{rust}({})", rust_inputs.join(", ")),
                rust_want.to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::{translate, translate_doc_tests, translate_docs, translate_tests};

    #[test]
    fn range_text_keeps_literal_spelling_in_test_metadata() {
        // An actual tab in Blasto becomes an escape in generated Rust.
        let source = "fn label(n:u8)->str { \"n\t\" }\n\
                      test for n in 1..3 { label(n) == \"n\t\" }\n\
                      fn main(){}";
        let code = translate_docs(source).unwrap();
        assert_eq!(code.tests.len(), 2);
        for (n, case) in (1..3).zip(&code.tests) {
            assert_eq!(case.expr, format!("label({n})"));
            assert_eq!(case.want, "\"n\t\"");
            assert_eq!(case.calls, ["label"]);
            assert_eq!(case.line, 2);
        }
        assert!(translate_doc_tests(source, false).unwrap().tests.is_empty());
    }

    #[test]
    fn range_cases_preserve_order_lines_and_names() {
        let source = "fn for(n:u8)->u8 { n }\n\
                      fn price.check(x:u8,y:u8,flag:bool)->u8 { x }\n\
                      test for(1) == 1\n\
                      test for price in 4..7 {\n\
                          price.check(price, price, true) == price;\n\
                      }\n\
                      test for(9) == 9\nfn main(){}";
        let code = translate_docs(source).unwrap();
        assert_eq!(code.tests.len(), 5);
        assert_eq!(code.tests[0].expr, "for(1)");
        assert_eq!(code.tests[1].expr, "price.check(4, 4, true)");
        assert_eq!(code.tests[2].want, "5");
        assert_eq!(code.tests[3].line, 4);
        assert_eq!(code.tests[3].calls, ["price.check"]);
        assert_eq!(code.tests[4].expr, "for(9)");
        assert!(!code.has_loops);
        assert_eq!(code.lines.len(), code.rust.lines().count());
        assert!(translate_doc_tests(source, false).unwrap().tests.is_empty());
    }

    #[test]
    fn limit_counts_all_ranges_but_excludes_ordinary_tests() {
        let source = "test f(1) == 1 test for n in 0..128 { f(n) == n }
                  test for x in 128..256 { f(x) == x } fn f(x:u8)->u8{x} fn main(){}";
        assert_eq!(translate_tests(source).unwrap().tests.len(), 257);
        assert!(translate(&source.replace("128..256", "128..257")).is_err());
        assert!(
            translate(&source.replace("0..128", "18446744073709551614..18446744073709551615"))
                .is_ok()
        );
    }

    #[test]
    fn reject_empty_oversize_or_computed_cases() {
        for range in [
            "1..1",
            "3..1",
            "0..257",
            "-1..3",
            "0..18446744073709551616",
            "1..max",
        ] {
            assert!(translate(&format!(
                "test for n in {range} {{ f(n) == n }} fn main(){{}}"
            ))
            .is_err());
        }
        for body in [
            "f(1) == n",
            "f(n + 1) == 0",
            "f(n) == f(n)",
            "f(g(n)) == 0",
            "f(n) == n + 1",
            "f(n) == 0 test g(n) == 1",
            "f(x) == n",
            "main(n) == 0",
            "math.min(n, 0) == 0",
            "f(n) == 0u8",
        ] {
            assert!(
                translate(&format!("test for n in 0..3 {{ {body} }} fn main(){{}}")).is_err(),
                "{body}"
            );
        }
        let huge = "x".repeat(520);
        assert!(translate(&format!(
            "test for n in 0..3 {{ {huge}(n) == 0 }} fn main(){{}}"
        ))
        .is_err());
    }
}
