// !!! YOUR SOLUTION DOES NOT GO HERE !!!
// This file is not graded. Write your solution in `src/shared.rs`.

//! You can assume `MyRc` and `MyRefCell` work like `Rc` and `RefCell`.

use std::ops::{Deref, DerefMut};

/// `MyRc<T>` works like `Rc<T>`.
pub trait MyRc<T>: Deref<Target = T> {
    fn new(v: T) -> Self;
    /// Like `Rc::clone`: returns a new `MyRc` to the same value. The pointed value is not copied.
    fn clone(&self) -> Self;
}

/// `MyRefCell<T>` works like `RefCell<T>`.
pub trait MyRefCell<T> {
    fn new(v: T) -> Self;
    /// Like `RefCell::borrow`.
    fn borrow(&self) -> impl Deref<Target = T> + '_;
    /// Like `RefCell::borrow_mut`.
    fn borrow_mut(&self) -> impl DerefMut<Target = T> + '_;
}

/// A list whose tail is shared through `P`, a `MyRc` to a `MyRefCell` of the tail.
pub enum List<P> {
    Cons(i64, P),
    Nil,
}
