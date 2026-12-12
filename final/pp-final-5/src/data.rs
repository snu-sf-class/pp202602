// !!! YOUR SOLUTION DOES NOT GO HERE !!!
// This file is not graded. Write your solution in `src/chain.rs`.

/// The width and the height of the board.
pub const N: usize = 6;

#[derive(Debug, PartialEq)]
pub struct Bomb {
    name: String,
}

impl Bomb {
    pub fn new(name: &str) -> Bomb {
        Bomb {
            name: String::from(name),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

/// A cell of the board.
#[derive(Debug, PartialEq)]
pub enum Cell {
    /// No bomb.
    Empty,
    /// A bomb.
    Bomb(Bomb),
}

const EMPTY: Cell = Cell::Empty;
const EMPTY_ROW: [Cell; N] = [EMPTY; N];

/// An `N` x `N` board. `(0, 0)` is the top-left cell.
pub struct Board {
    cells: [[Cell; N]; N],
}

impl Board {
    /// Creates a board whose cells are all empty.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Board {
        Board {
            cells: [EMPTY_ROW; N],
        }
    }

    /// Returns the cell at `(x, y)`. Panics if `x >= N` or `y >= N`.
    pub fn get(&self, x: usize, y: usize) -> &Cell {
        &self.cells[y][x]
    }

    /// Returns the cell at `(x, y)` as a mutable reference.
    /// Panics if `x >= N` or `y >= N`.
    pub fn get_mut(&mut self, x: usize, y: usize) -> &mut Cell {
        &mut self.cells[y][x]
    }
}
