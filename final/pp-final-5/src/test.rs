// !!! YOUR SOLUTION DOES NOT GO HERE !!!
// This file is not graded. Write your solution in `src/chain.rs`.

#[cfg(test)]
mod tests {
    use crate::data::*;

    /// Builds a board from strings, one per row.
    /// A `.` is an empty cell and any other letter represents a 
    /// bomb named by that letter.
    #[allow(clippy::needless_range_loop)]
    fn board(rows: [&str; N]) -> Board {
        let mut b = Board::new();
        for y in 0..N {
            for (x, c) in rows[y].chars().enumerate() {
                if c != '.' {
                    *b.get_mut(x, y) = Cell::Bomb(Bomb::new(&c.to_string()));
                }
            }
        }
        b
    }

    /// The rows of a board, in the format of `board`.
    fn rows(b: &Board) -> Vec<String> {
        let mut v = Vec::new();
        for y in 0..N {
            let mut row = String::new();
            for x in 0..N {
                match b.get(x, y) {
                    Cell::Empty => row.push('.'),
                    Cell::Bomb(bomb) => row.push_str(bomb.name()),
                }
            }
            v.push(row);
        }
        v
    }

    /// The sorted names of `bombs`.
    fn names_sorted(bombs: &Vec<Bomb>) -> Vec<&str> {
        let mut v = Vec::new();
        for b in bombs {
            v.push(b.name());
        }
        v.sort();
        v
    }

    fn round_names(rounds: &Vec<Vec<Bomb>>) -> Vec<Vec<&str>> {
        let mut v = Vec::new();
        for r in rounds {
            v.push(names_sorted(r));
        }
        v
    }

    fn example() -> Board {
        board([
            "a..b..", //
            "......", //
            "d..c..", //
            "......", //
            "......", //
            ".....e", //
        ])
    }

    #[test]
    fn run_example() {
        let mut b = example();
        let rounds = b.run("a");
        assert_eq!(
            round_names(&rounds),
            vec![vec!["a"], vec!["b", "d"], vec!["c"]]
        );
        assert_eq!(
            rows(&b),
            vec!["......", "......", "......", "......", "......", ".....e"]
        );
    }

    #[test]
    fn run_from_the_middle() {
        let mut b = example();
        let rounds = b.run("c");
        assert_eq!(
            round_names(&rounds),
            vec![vec!["c"], vec!["b", "d"], vec!["a"]]
        );
    }

    #[test]
    fn run_long_chain() {
        let mut b = board([
            "a.....", //
            "....f.", //
            "......", //
            "b.c...", //
            "......", //
            "..d..e", //
        ]);
        let rounds = b.run("a");
        assert_eq!(
            round_names(&rounds),
            vec![vec!["a"], vec!["b"], vec!["c"], vec!["d"], vec!["e"]]
        );
        assert_eq!(
            rows(&b),
            vec!["......", "....f.", "......", "......", "......", "......"]
        );
    }

    #[test]
    fn run_lit_twice() {
        // `h` is lit by both `d` and `e` in the same round.
        let mut b = board([
            "..b...", //
            "......", //
            "c.a.d.", //
            "......", //
            "..e.h.", //
            "f....g", //
        ]);
        let rounds = b.run("a");
        assert_eq!(
            round_names(&rounds),
            vec![
                vec!["a"],
                vec!["b", "c", "d", "e"],
                vec!["f", "h"],
                vec!["g"]
            ]
        );
        assert_eq!(
            rows(&b),
            vec!["......", "......", "......", "......", "......", "......"]
        );
    }

    #[test]
    fn run_unknown_name() {
        let mut b = example();
        assert!(b.run("z").is_empty());
        assert_eq!(
            rows(&b),
            vec!["a..b..", "......", "d..c..", "......", "......", ".....e"]
        );
    }
}
