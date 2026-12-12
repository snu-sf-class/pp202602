// !!! YOUR SOLUTION DOES NOT GO HERE !!!
// This file is not graded. Write your solution in `src/shared.rs`.

#[cfg(test)]
mod tests {
    use crate::data::*;
    use crate::shared::*;
    use std::cell::RefCell;
    use std::ops::{Deref, DerefMut};
    use std::rc::Rc;

    struct Cell(RefCell<List<Ptr>>);

    impl MyRefCell<List<Ptr>> for Cell {
        fn new(v: List<Ptr>) -> Self {
            Cell(RefCell::new(v))
        }
        fn borrow(&self) -> impl Deref<Target = List<Ptr>> + '_ {
            self.0.borrow()
        }
        fn borrow_mut(&self) -> impl DerefMut<Target = List<Ptr>> + '_ {
            self.0.borrow_mut()
        }
    }

    struct Ptr(Rc<Cell>);

    impl Deref for Ptr {
        type Target = Cell;
        fn deref(&self) -> &Cell {
            &self.0
        }
    }

    impl MyRc<Cell> for Ptr {
        fn new(v: Cell) -> Self {
            Ptr(Rc::new(v))
        }
        fn clone(&self) -> Self {
            Ptr(Rc::clone(&self.0))
        }
    }

    #[test]
    fn run_works() {
        run::<Ptr, Cell>();
    }
}
