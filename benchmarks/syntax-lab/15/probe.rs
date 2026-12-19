
// Read syntax offsets only. Discard the Rust translation without compiling it.
fn main() {
    let source = std::io::read_to_string(std::io::stdin()).unwrap();
    let spans = frontend::translate_docs(&source).ok().and_then(|code| {
        let ([helper], [first, main]) = (&code.functions[..], &code.declarations[..]) else {
            return None;
        };
        if !source.starts_with("fn ")
            || !helper.pure
            || first.name != helper.name
            || main.name != "main"
            || !code.tests.is_empty()
            || !code.records.is_empty()
            || !code.routes.is_empty()
        {
            return None;
        }
        Some([helper.body.start, helper.body.end, first.body.end])
    });
    println!("{}", serde_json::to_string(&spans).unwrap());
}
