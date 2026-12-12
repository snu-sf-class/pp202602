package pp202602.final2

import scala.language.implicitConversions
import munit.FunSuite
import Final2.{withTruncation, withCount}

// A processor that starts from `init` and combines it with each input using `op`.
def makeProc(init: Int, op: (Int, Int) => Int): DynDP[Int] =
  given DataProcessor[Int, Int] with
    extension (d: Int)
      def input(i: Int) = op(d, i)
      def output = d.toString
  init

// Gives the inputs to `p` in order and returns the output.
def run[I](p: DynDP[I], inputs: List[I]): String =
  p.DI.output(inputs.foldLeft(p.*)(p.DI.input(_)(_)))

val sum = makeProc(0, _ + _)
val mult = makeProc(1, _ * _)

class TruncationSuite extends FunSuite:
  test("2-1: withTruncation"):
    assertEquals(run(withTruncation(sum), List(1.5, 2.0, -0.7)), "3")
    assertEquals(run(withTruncation(mult), List(2.5, -3.9)), "-6")
    assertEquals(run(withTruncation(sum), Nil), "0")

class CountSuite extends FunSuite:
  test("2-2: withCount"):
    assertEquals(run(withCount(sum), Nil), "The result of 0 inputs is: 0")
    assertEquals(run(withCount(sum), List(10, 20)), "The result of 2 inputs is: 30")
    assertEquals(run(withCount(mult), List(5)), "The result of 1 inputs is: 5")

  test("2-2: withCount stacked (also uses 2-1)"):
    assertEquals(
      run(withCount(withTruncation(sum)), List(1.5, 2.0, -0.7)),
      "The result of 3 inputs is: 3"
    )
    assertEquals(
      run(withCount(withCount(sum)), List(10, 20)),
      "The result of 2 inputs is: The result of 2 inputs is: 30"
    )
