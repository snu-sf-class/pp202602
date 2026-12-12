package pp202602.final1

/**
  * Problem 1 (35 points): Points and deltas
  *
  * `Point[P, D]` (see `Data.scala`) describes values of type `P` where you can take
  * the delta between two points and move a point by a delta, with deltas of type `D`.
  *
  * In this problem, you will implement `Point` for integers, pairs, and times of day,
  * and define an iterator that divides the segment between any two points
  * into equal parts.
  *
  * Each subproblem is graded independently as long as `Main.scala` compiles without errors.
  */
object Final1:

  /**
    * Problem 1-1 (5 points): Integer
    *
    * Implement `Point` for integers, where the delta is the difference between the two integers.
    *
    * Examples:
    *   - `5.deltaFrom(8) == -3`
    *   - `5.addDelta(-3) == 2`
    */
  given intPoint: Point[Int, Int] with
    extension (p: Int)
      def deltaFrom(q: Int): Int = ???
      def addDelta(d: Int): Int = ???

  /**
    * Problem 1-2 (5 points): Pair
    *
    * Implement `Point` for pairs `(P1, P2)` whenever `P1` and `P2` are both point types.
    * The delta is the pair of the componentwise deltas.
    *
    * For this problem, you need to add `using` parameters to `pairPoint` so that it
    * finds the `Point` instances for `P1` and `P2`.
    *
    * Examples:
    *   - `(3, 10).deltaFrom((1, 4)) == (2, 6)`
    *   - `(3, 10).addDelta((-1, 5)) == (2, 15)`
    *   - `((1, 2), 3).deltaFrom(((0, 0), 1)) == ((1, 2), 2)`
    */
  given pairPoint[P1, D1, P2, D2]: Point[(P1, P2), (D1, D2)] with
    extension (p: (P1, P2))
      def deltaFrom(q: (P1, P2)): (D1, D2) = ???
      def addDelta(d: (D1, D2)): (P1, P2) = ???

  /**
    * Problem 1-3 (10 points): Time of day
    *
    * Implement `Point` for 24-hour times of day, where the delta is a number of minutes.
    * Times wrap around at midnight, so every `TimeOfDay` you return must be between 0:00 and 23:59.
    * You may assume every `TimeOfDay` input is also in this range.
    *
    *   - `a.deltaFrom(b)` is the smallest number of minutes going forward from `b` to `a`.
    *     The result is thus always between 0 and 1439.
    *   - `addDelta` takes any integer delta, including negative deltas and deltas
    *     longer than a day.
    *
    * Examples:
    *   - `TimeOfDay(1, 0).deltaFrom(TimeOfDay(23, 0)) == 120`
    *   - `TimeOfDay(23, 0).deltaFrom(TimeOfDay(1, 0)) == 1320`
    *   - `TimeOfDay(23, 30).addDelta(45) == TimeOfDay(0, 15)`
    *   - `TimeOfDay(0, 15).addDelta(-45) == TimeOfDay(23, 30)`
    *
    * Note: In Scala, the remainder operation `a % b` can be negative when `a` is negative
    * (for example, `-30 % 1440 == -30`).
    */
  given timePoint: Point[TimeOfDay, Int] with
    extension (p: TimeOfDay)
      def deltaFrom(q: TimeOfDay): Int = ???
      def addDelta(d: Int): TimeOfDay = ???

  /**
    * Problem 1-4 (15 points): Dividing a segment
    *
    * Consider the segment between two points `start` and `end`, divided into `n` equal parts.
    * Define an iterator that returns the `n + 1` dividing points in order, from `start` to `end`.
    *
    * Informally, the k-th point (counting from 0) is `start + (end - start) * k / n`.
    * Because the delta type is `Int`, this point might not be exactly representable.
    * In that case, use the `divRound` helper we provide in `Data.scala` to round it to the closest point.
    *
    * To do this:
    *   - Define the `Segment[P]` class to hold the iterator's state.
    *   - Define `divideSegment(start, end, n)`, which returns a `Segment[P]`.
    *   - Implement the `Iter` instance for `Segment[P]`.
    *
    * You may assume that:
    *   - `n > 0`.
    *   - For every `a` and `b`, `a.addDelta(0) == a` and `b.addDelta(a.deltaFrom(b)) == a`.
    *
    * Examples:
    *   - `divideSegment(0, 10, 4)` yields 0, 3, 5, 8, 10.
    *     (10 * 1 / 4 = 2.5 is rounded to 3, and 10 * 3 / 4 = 7.5 is rounded to 8.)
    *   - `divideSegment(10, 0, 4)` yields 10, 7, 5, 2, 0.
    *     (-10 * 1 / 4 = -2.5 is rounded to -3, and -10 * 3 / 4 = -7.5 is rounded to -8.)
    *   - `divideSegment(TimeOfDay(23, 0), TimeOfDay(1, 0), 4)` yields
    *     23:00, 23:30, 0:00, 0:30, 1:00.
    */
  class Segment[P](
    // TODO: Add the fields you need.
  )
  
  def divideSegment[P](start: P, end: P, n: Int): Segment[P] = ???

  given segmentIter[P](using Point[P, Int]): Iter[Segment[P], P] with
    extension (i: Segment[P])
      def getValue: Option[P] = ???
      def getNext: Segment[P] = ???