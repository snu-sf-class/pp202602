//! Problem 3 (10 points): Lifetimes of `split_pair`
//!
//! Write the lifetimes in the signature of `split_pair` so that `cargo test`
//! compiles and passes. See `test.rs` for how it is used.
//!
//! Note: the given skeleton doesn't compile until you write the lifetimes.
//!
//! There are no hidden tests: if `cargo test` passes and you follow the restrictions,
//! you get full points.
//!
//! Restrictions:
//!   - Do not change the name, the parameter types, or the return type,
//!     except for adding lifetime annotations and bounds.
//!   - Do not change the function body.

pub fn split_pair(line: &str, sep: &str, default: &str) -> (&str, &str) {
    // DON'T MODIFY THE FUNCTION BODY
    match line.find(sep) {
        Some(i) => (&line[..i], &line[i + sep.len()..]),
        None => (line, default),
    }
}
