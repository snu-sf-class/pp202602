package pp202602.final1

import munit.FunSuite
import Final1.{given, *}

class IntPointSuite extends FunSuite:
  test("1-1: intPoint"):
    assertEquals(5.deltaFrom(8), -3)
    assertEquals(5.addDelta(-3), 2)

class PairPointSuite extends FunSuite:
  test("1-2: pairPoint"):
    val d1: (Int, Int) = (3, 10).deltaFrom((1, 4))
    assertEquals(d1, (2, 6))
    assertEquals((3, 10).addDelta((-1, 5)), (2, 15))
    val d2: ((Int, Int), Int) = ((1, 2), 3).deltaFrom(((0, 0), 1))
    assertEquals(d2, ((1, 2), 2))

  test("1-2: pairPoint with different point types (also uses 1-3)"):
    val d: (Int, Int) = (TimeOfDay(1, 0), 5).deltaFrom((TimeOfDay(23, 0), 2))
    assertEquals(d, (120, 3))
    assertEquals((TimeOfDay(23, 30), 1).addDelta((45, -1)), (TimeOfDay(0, 15), 0))

class TimePointSuite extends FunSuite:
  test("1-3: timePoint"):
    assertEquals(TimeOfDay(1, 0).deltaFrom(TimeOfDay(23, 0)), 120)
    assertEquals(TimeOfDay(23, 0).deltaFrom(TimeOfDay(1, 0)), 1320)
    assertEquals(TimeOfDay(23, 30).addDelta(45), TimeOfDay(0, 15))
    assertEquals(TimeOfDay(0, 15).addDelta(-45), TimeOfDay(23, 30))

class SegmentSuite extends FunSuite:
  private def points[P](s: Segment[P])(using Iter[Segment[P], P]): List[P] =
    s.getValue match
      case None => Nil
      case Some(p) => p :: points(s.getNext)

  test("1-4: divideSegment for integers (also uses 1-1)"):
    assertEquals(points(divideSegment(0, 10, 4)), List(0, 3, 5, 8, 10))
    assertEquals(points(divideSegment(10, 0, 4)), List(10, 7, 5, 2, 0))

  test("1-4: divideSegment for times of day (also uses 1-3)"):
    assertEquals(
      points(divideSegment(TimeOfDay(23, 0), TimeOfDay(1, 0), 4)),
      List(TimeOfDay(23, 0), TimeOfDay(23, 30), TimeOfDay(0, 0), TimeOfDay(0, 30), TimeOfDay(1, 0))
    )
