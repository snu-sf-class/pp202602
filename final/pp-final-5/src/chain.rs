//! Problem 5 (25 points): Chain reaction
//!
//! Consider bombs laid out on a board (see `Bomb`, `Cell`, and `Board` in `data.rs`).
//! Implement `Board::run(name: &str)`, which runs a chain of explosions in rounds and
//! returns the bombs that exploded in each round:
//!   - In the first round, only the bomb named `name` explodes.
//!   - When a bomb explodes, it lights every bomb in the same row or column.
//!   - A lit bomb explodes in the next round.
//!   - A bomb that exploded leaves the board.
//!
//! Example:
//!
//!          x: 0 1 2 3 4 5
//!     y: 0    a . . b . .
//!        1    . . . . . .
//!        2    d . . c . .
//!        3    . . . . . .
//!        4    . . . . . .
//!        5    . . . . . e
//!
//!   `run("a")` returns `[[a], [b, d], [c]]`:
//!     - Round 1: `a` explodes. It lights `b` (same row) and `d` (same column).
//!     - Round 2: `b` and `d` explode. Both light `c`.
//!     - Round 3: `c` explodes. It lights nothing.
//!   Afterwards, only `e` is left on the board.
//!
//! Notes on Rust syntax:
//!   - `while cond { ... }` repeats the body as long as `cond` is true.
//!   - `loop { ... }` repeats the body until `break` exits the loop.
//!   - `for i in 0..n { ... }` runs the body for `i = 0, 1, ..., n - 1`.
//!
//! Notes on `Vec`:
//!   - `Vec` is a growable array. It plays the role of Scala's `List` here,
//!     but you add elements to the end, not the front.
//!   - `Vec::new()` creates an empty vector.
//!   - `v.push(x)` appends `x` to the end of `v`.
//!   - `v.len()` returns the number of elements in `v`.
//!   - `for x in v { ... }` moves the elements out of `v` one by one, in order.
//!     (`for x in &v` borrows them instead.)
//!
//! Hint: `std::mem::replace` may be useful.
//!
//! Restrictions:
//!   - From the standard library, you may use only `Vec`, `Option`, and
//!     the functions in `std::mem`.

use crate::data::*;

impl Board {
    /// Runs a chain of explosions starting from the bomb named `name`, as
    /// described above. Returns the bombs that exploded in each round, in
    /// order. The bombs of each round may be in any order. If there is no bomb
    /// named `name`, nothing happens and it returns an empty vector.
    ///
    /// You may assume that no two bombs on the board have the same name.
    pub fn run(&mut self, name: &str) -> Vec<Vec<Bomb>> {
        todo!()
    }
}
