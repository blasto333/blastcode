//! Separate test files. Only the local test command can show extra results.
//! Never forward hidden suite data or diagnostics during repair or generation.
use crate::backend::{compile, Failure, Scratch};
use crate::frontend::{self, Translation};
use crate::generation::{after_literal, direct_call};
use crate::{replay, Options};
use std::fs;
use std::io::Read;
use std::path::Path;

pub const LIMIT: u64 = 16 * 1024;

fn invalid() -> Failure {
    Failure::new("hidden_tests", "provide a file up to 16 KiB with direct tests of the selected helper and literal inputs and answers")
}

fn read(path: &Path) -> Result<String, Failure> {
    let mut text = String::new();
    if !fs::metadata(path).is_ok_and(|meta| meta.is_file()) {
        return Err(invalid());
    }
    fs::File::open(path)
        .and_then(|file| file.take(LIMIT + 1).read_to_string(&mut text))
        .map_err(|_| invalid())?;
    if text.len() as u64 > LIMIT {
        return Err(invalid());
    }
    Ok(text)
}

fn validate(text: &str, name: &str) -> Result<usize, Failure> {
    validate_calls(text, |expr| direct_call(expr, name))
}

fn validate_calls(text: &str, allowed: impl Fn(&str) -> bool) -> Result<usize, Failure> {
    let parsed = frontend::translate_tests(&format!("function main(): void {{}}\n{text}"))
        .map_err(|_| invalid())?;
    if !parsed.functions.is_empty()
        || !parsed.records.is_empty()
        || !parsed.enums.is_empty()
        || parsed.tests.is_empty()
        || parsed
            .tests
            .iter()
            .any(|case| !allowed(&case.expr) || after_literal(&case.want) != Some(""))
    {
        return Err(invalid());
    }
    Ok(parsed.tests.len())
}

// The local test command can check several pure helpers. Repair still
// requires a single selected helper and never uses this reporting path.
pub(crate) fn visible(path: &Path, program: &Translation) -> Result<String, Failure> {
    let invalid =
        |_| {
            Failure::new("extra_tests",
        "provide up to 16 KiB of direct tests of pure helpers with literal inputs and answers")
        };
    let text = read(path).map_err(invalid)?;
    validate_calls(&text, |expr| {
        program
            .functions
            .iter()
            .any(|helper| helper.pure && direct_call(expr, &helper.name))
    })
    .map_err(invalid)?;
    Ok(text)
}

#[derive(Default)]
pub struct Suite<'a> {
    path: Option<&'a Path>,
    text: String,
    count: usize,
}

impl<'a> Suite<'a> {
    pub fn load(opt: &'a Options, source: &str, program: &Translation) -> Result<Self, Failure> {
        let Some(path) = opt.hidden_tests.as_deref() else {
            return Ok(Self::default());
        };
        let mut helpers = program
            .functions
            .iter()
            .filter(|f| f.pure && opt.function.as_ref().is_none_or(|name| *name == f.name));
        let (Some(helper), None) = (helpers.next(), helpers.next()) else {
            return Err(Failure::new(
                "scope",
                "select one pure helper with --function <name>",
            ));
        };
        let text = read(path)?;
        let count = validate(&text, &helper.name)?;
        let suite = Self {
            path: Some(path),
            text,
            count,
        };
        // Reject wrong input and output types before contacting a provider.
        let combined = suite.combined(source)?;
        if opt.pr {
            // A second copy of a public case adds no extra coverage.
            let direct =
                |case: &frontend::TestCase| frontend::literal_call(&case.expr, &helper.name, false);
            let public: std::collections::HashSet<_> =
                program.tests.iter().filter_map(direct).collect();
            if combined
                .tests
                .iter()
                .skip(program.tests.len())
                .filter_map(direct)
                .all(|call| public.contains(&call))
            {
                return Err(Failure::new(
                    "hidden_tests",
                    "--pr needs at least one separate input",
                ));
            }
        }
        let scratch = Scratch::new(&std::env::temp_dir())?;
        compile(&scratch, &combined, &Options::default(), true).map_err(|_| invalid())?;
        Ok(suite)
    }

    fn combined(&self, source: &str) -> Result<Translation, Failure> {
        frontend::translate_tests(&format!("{source}\n{}", self.text)).map_err(|_| invalid())
    }

    pub fn current(&self) -> Result<(), Failure> {
        if self
            .path
            .is_some_and(|path| !read(path).is_ok_and(|text| text == self.text))
        {
            return Err(Failure::new(
                "stale",
                "hidden tests changed during verification",
            ));
        }
        Ok(())
    }

    pub fn verify(&self, source: &str) -> Result<(), Failure> {
        if self.count == 0 {
            return Ok(());
        }
        self.current()?;
        let failed = || {
            Failure::new(
                "hidden_regression",
                "hidden checks did not pass on both targets",
            )
        };
        let results = replay::cross_check(&self.combined(source)?).map_err(|_| failed())?;
        if results.iter().any(|result| !result.passed) {
            return Err(failed());
        }
        self.current()
    }

    pub fn json(&self) -> String {
        if self.count == 0 {
            String::new()
        } else {
            format!(r#","hidden_tests":{}"#, self.count)
        }
    }

    pub fn report(&self) {
        if self.count > 0 {
            println!(
                "Hidden tests passed on native and WebAssembly: {}",
                self.count
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_coverage_is_based_on_literal_values_not_their_spelling() {
        let input = r#"label("tea", -2, true)"#;
        for call in [
            "label('tea', -02, true,)",
            "label(`tea`, // same value\n -(2), true)",
            "((label(('tea'), (-2), (true),)))",
        ] {
            assert_eq!(
                frontend::literal_call(call, "label", false).as_deref(),
                Some(input)
            );
            assert_eq!(frontend::literal_call(call, "label", true), None);
        }
        assert_eq!(
            frontend::literal_call(input, "label", true).as_deref(),
            Some(input)
        );
        for other in [
            "label(`${name}`, -2, true)",
            "label('tea', (1 - 3), true)",
            "label('tea', -2, true); test(other() === true)",
        ] {
            assert_eq!(frontend::literal_call(other, "label", false), None);
        }
    }

    #[test]
    fn separate_tests_require_literal_examples_of_one_helper() {
        assert_eq!(
            validate("// extra cart\ntest(total(5, 4) === 20);", "total").unwrap(),
            1
        );
        for sample in [
            "",
            "// no cases",
            "test(total(5, 4) === total(5, 4));",
            "test(total(price(), 4) === 20);",
            "test(total(`${price()}`, 4) === 20);",
            "test(total(5, 4) === `${total(5, 4)}`);",
            "test(actual(5, 4) === 20);",
            "test(total(5, 4) === 20); function other(): u8 { return 1; }",
            "test(total(5, 4) === 20); function main(): void {}",
        ] {
            assert!(validate(sample, "total").is_err());
        }
    }
}
