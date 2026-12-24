//! Public declarations form a closed graph. Resolve after discovery so forward
//! references, inferred object types and cycles have the same rules everywhere.
use super::{Parsed, Parser, Translation};
use std::collections::{HashMap, HashSet};
use std::ops::Range;

#[derive(Debug, Default)]
pub(super) struct Exports {
    dependencies: HashMap<String, Vec<(String, usize)>>,
    // Zero-based generated line ranges, independent of source layout. Only
    // compiler-owned support code and explicitly exported items enter this list.
    runtime: Vec<Range<usize>>,
    items: Vec<(String, Range<usize>)>,
}

impl Parser<'_> {
    pub(super) fn check_exports(&mut self, exports: &Exports) -> Parsed<()> {
        let graph = &exports.dependencies;
        let first = graph
            .iter()
            .flat_map(|(caller, refs)| {
                refs.iter()
                    .map(move |(name, offset)| (caller, name, *offset))
            })
            .filter(|(_, name, _)| !graph.contains_key(*name))
            .min_by_key(|(_, _, offset)| *offset);
        if let Some((caller, name, offset)) = first {
            self.rest = &self.source[offset..];
            if !self.declared.contains(name.as_str())
                && !self.record_types.iter().any(|r| &r.name == name)
                && !self.enum_types.iter().any(|e| &e.name == name)
            {
                return self.error(format!(
                    "unknown function `{name}` in exported function `{caller}`"
                ));
            }
            return self.error(format!(
                "`{caller}` is exported but `{name}` is not. Use only public helpers and types or keep `{caller}` private."
            ));
        }
        Ok(())
    }
}

impl Translation {
    pub(super) fn export(&mut self, name: &str, start: usize, dependencies: Vec<(String, usize)>) {
        self.exports
            .dependencies
            .insert(name.to_owned(), dependencies);
        self.export_part(name, start);
    }

    pub(super) fn export_part(&mut self, name: &str, start: usize) {
        self.exports
            .items
            .push((name.to_owned(), start..self.lines.len()));
    }

    pub(super) fn runtime(&mut self, text: &str) {
        let start = self.lines.len();
        for line in text.lines() {
            self.emit(1, line);
        }
        self.keep_from(start);
    }

    /// Keep every line from `start` on, whichever function is exported.
    pub(super) fn keep_from(&mut self, start: usize) {
        self.exports.runtime.push(start..self.lines.len());
    }

    pub(crate) fn export_standalone(&mut self, index: usize) {
        let handler = &mut self.declarations[index];
        handler.exported = true;
        self.exports
            .items
            .push((handler.name.clone(), handler.generated.clone()));
        self.exports
            .dependencies
            .insert(handler.name.clone(), Vec::new());
    }

    pub(super) fn is_export(&self, name: &str) -> bool {
        self.exports.dependencies.contains_key(name)
    }

    pub(crate) fn has_exports(&self) -> bool {
        !self.exports.dependencies.is_empty()
    }

    // Run only after rustc has checked the entire program. Never rely on
    // optimizations to remove private functions, tests or record codecs.
    pub(crate) fn select_export(&mut self, root: &str, dispatch_start: usize) {
        let mut reached = HashSet::new();
        let mut pending = vec![root];
        while let Some(name) = pending.pop() {
            if reached.insert(name) {
                for (dependency, _) in &self.exports.dependencies[name] {
                    pending.push(dependency);
                }
            }
        }
        let mut keep = vec![false; self.lines.len()];
        keep[dispatch_start..].fill(true);
        for lines in &self.exports.runtime {
            keep[lines.clone()].fill(true);
        }
        for (name, lines) in &self.exports.items {
            if reached.contains(name.as_str()) {
                keep[lines.clone()].fill(true);
            }
        }
        let rust = std::mem::take(&mut self.rust);
        let origins = std::mem::take(&mut self.lines);
        let mut sites = std::mem::take(&mut self.slice_sites);
        for (index, ((line, origin), keep)) in rust.lines().zip(origins).zip(keep).enumerate() {
            if keep {
                if let Some(columns) = sites.remove(&index) {
                    self.slice_sites.insert(self.lines.len(), columns);
                }
                self.emit(origin, line);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{
        translate, translate_browser, translate_docs, translate_server, translate_tests,
    };

    #[test]
    fn private_calls_point_to_the_original_reference_in_every_mode() {
        let source = r#"export function show(): string {
    // secret()
    return "茶 secret()" + secret();
}
function secret(): string { return "staff"; }
function main(): void {}"#;
        for parse in [
            translate,
            translate_browser,
            translate_docs,
            translate_server,
            translate_tests,
        ] {
            let error = parse(source).unwrap_err();
            assert_eq!((error.line, error.column), (3, 27));
            assert!(error
                .message
                .contains("`show` is exported but `secret` is not"));
        }
    }

    #[test]
    fn missing_helpers_are_distinct_from_private_helpers() {
        let err =
            translate("export function count(): u8 { return seats(); } function main(): void {}")
                .unwrap_err();
        assert!(err.message.contains("unknown function `seats`"));
    }

    #[test]
    fn both_inferred_and_named_interfaces_are_dependencies() {
        for value in [
            "const item = { note: x };",
            "const item: Note = { note: x };",
        ] {
            let source = format!(
                "export function show(x: string): string {{ {value} return JSON.stringify(item); }}
                 interface Note {{ note: string; }} function main(): void {{}}"
            );
            let error = translate(&source).unwrap_err();
            assert!(error.message.contains("`Note`"), "{error:?}");
            translate(&source.replace("interface", "export interface")).unwrap();
        }
    }

    #[test]
    fn client_rust_includes_only_reached_items_even_on_one_source_line() {
        let mut code = translate_browser(concat!(
            "function secret(): string { return \"staff\"; } ",
            "export function a(n: u8): u8 { return n === 0 ? 0 : ns.b(n - 1); } ",
            "export function ns.b(n: u8): u8 { return a(n); } ",
            "export function unused(): string { return \"other\"; } ",
            "function main(@stdin text: string): void { console.log(text); } ",
            "test(secret() === \"staff\");",
        ))
        .unwrap();
        let start = code.lines.len();
        code.emit(1, "fn main() {}");
        code.select_export("a", start);
        assert_eq!(code.lines.len(), code.rust.lines().count());
        assert!(code.rust.contains("fn f_a(") && code.rust.contains("fn ns_2_ns_b("));
        for private in [
            "secret",
            "staff",
            "unused()",
            "other\"",
            "blasto_original_main",
            "blasto_check_tests",
        ] {
            assert!(!code.rust.contains(private), "{private}");
        }
    }
}
