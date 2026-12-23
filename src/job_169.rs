//! Count LF or CRLF lines, including a final unterminated line.
//! Unicode whitespace separates words. A line with no words is blank.
//!
//! Build with `rustc --edition=2021 src/job_169.rs -o .scratch/job_169`.
//! Pipe text in or redirect up to 1 MiB of UTF-8 from a file.

include!("stdin.rs.template");

fn main() {
    let input = blasto_read_stdin();
    let mut lines = 0;
    let mut blank_lines = 0;
    let mut words = 0;

    for line in input.lines() {
        let line_words = line.split_whitespace().count();
        lines += 1;
        if line_words == 0 {
            blank_lines += 1;
        }
        words += line_words;
    }

    println!("lines: {lines}\nblank lines: {blank_lines}\nwords: {words}");
}
