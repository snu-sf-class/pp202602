// A copy of the given `src/shared.rs`, for reference.
// This file is not compiled or graded.

//! Problem 4 (10 points): Sharing a list with `MyRc` and `MyRefCell`
//!
//! `List<P>` (see `data.rs`) is a list whose tail is shared through `MyRc` and changed
//! through `MyRefCell`. `MyRc` and `MyRefCell` are traits, but you can use them just
//! like `Rc` and `RefCell`.
//!
//! The logic of `run` is already correct, but the code does not compile
//! because some of the following are missing:
//!   - calls to `clone`, `borrow`, and `borrow_mut`
//!   - `*`
//!
//! Add them so that `cargo test` compiles and passes.
//!
//! There are no hidden tests: if `cargo test` passes and you follow the restrictions,
//! you get full points.
//!
//! Restrictions:
//!   - Only add the items listed above. Do not change or remove any of the given code.

use crate::data::List::{Cons, Nil};
use crate::data::*;

/// `a`, `b`, and `c` share the list `[5]`. A change made through `b` is seen
/// through `a` and `c`.
pub fn run<P, C>()
where
    P: MyRc<C>,
    C: MyRefCell<List<P>>,
{
    // a = [5]
    let a = P::new(C::new(Cons(5, P::new(C::new(Nil)))));
    // b = [3, 5] and c = [4, 5], sharing `a` as their tail
    let b = Cons(3, a);
    let c = Cons(4, a);

    // Change the tail of `b` to [42].
    if let Cons(_, t) = b {
        t = Cons(42, P::new(C::new(Nil)));
    }

    // Both `a` and `c` see [42].
    if let Cons(x, _) = a {
        if let Cons(_, t) = c {
            if let Cons(y, _) = t {
                assert_eq!(x, 42);
                assert_eq!(y, 42);
            }
        }
    };
}
