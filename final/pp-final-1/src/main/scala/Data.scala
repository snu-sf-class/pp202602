/// !!! YOUR SOLUTION DOES NOT GO HERE !!!
/// This file is not graded. Write your solution in `src/main/scala/Main.scala`.

package pp202602.final1

// A point type `P` that can be moved by deltas of type `D`.
//
//   - `a.deltaFrom(b)`: the delta from `b` to `a` (`a - b`).
//   - `p.addDelta(d)`: the point `p` moved by `d` (`p + d`).
trait Point[P, D]:
  extension (p: P)
    def deltaFrom(q: P): D
    def addDelta(d: D): P

// The iterator type class.
trait Iter[I, A]:
  extension (i: I)
    def getValue: Option[A]
    def getNext: I

// A time of day, from 00:00 to 23:59.
case class TimeOfDay(hour: Int, minute: Int)

// `a / b` rounded to the nearest integer, with halves rounded away from zero.
//
// Requires: `b > 0`.
def divRound(a: Int, b: Int): Int =
  if a >= 0 then (2 * a + b) / (2 * b)
  else -((-2 * a + b) / (2 * b))
