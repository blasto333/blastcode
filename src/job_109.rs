/// Read one UTF-8 CSV row, optionally terminated by LF or CRLF.
/// A quote must start a field. Inside quotes, `""` means one literal quote.
/// Spaces and quoted line breaks are data. An empty row has one empty field.
pub fn read_csv_row(input: &str) -> Result<Vec<String>, &'static str> {
    // Match Blasto's standard input and growable list limits.
    if input.len() > 1024 * 1024 {
        return Err("text exceeds 1 MiB");
    }
    let row = input
        .strip_suffix("\r\n")
        .or_else(|| input.strip_suffix('\n'))
        .unwrap_or(input);
    let mut chars = row.chars().peekable();
    let mut fields = Vec::new();

    loop {
        if fields.len() == 1024 {
            return Err("list limit exceeded (1024 items)");
        }
        let mut field = String::new();
        if chars.next_if_eq(&'"').is_some() {
            loop {
                match chars.next() {
                    None => return Err("unclosed quote"),
                    Some('"') if chars.next_if_eq(&'"').is_none() => break,
                    Some(ch) => field.push(ch),
                }
            }
        } else {
            while let Some(ch) = chars.next_if(|&ch| ch != ',') {
                match ch {
                    '"' => return Err("quote in unquoted field"),
                    '\r' | '\n' => return Err("expected one CSV row"),
                    _ => field.push(ch),
                }
            }
        }
        fields.push(field);
        match chars.next() {
            Some(',') => continue,
            None => return Ok(fields),
            _ => return Err("expected comma after closing quote"),
        }
    }
}
