package pp202602.final2

/**
  * Problem 2 (20 points): DataProcessor transformers
  *
  * In `Data.scala`, we provide `DataProcessor[D, I]`, which generalizes `DataProcessor[D]` from
  * the lecture so that it can take inputs of any type `I`.
  *
  * In this problem, you will implement transformers that take a processor and return a new one.
  *
  * Each subproblem is graded independently as long as `Main.scala` compiles without errors.
  */
object Final2:

  /**
    * Problem 2-1 (10 points): Truncation
    *
    * Implement `withTruncation(p)`, which turns a data processor for integers into one for doubles.
    * The new processor drops the fractional part of each input and passes the result to `p`.
    *
    * You may use `x.toInt` to drop the fractional part of a `Double` `x`.
    *
    * Note: When you define a `DataProcessor` instance whose data type is `p.Data`,
    * calling `x.input(i)` on `x: p.Data` inside it calls the `input` you are defining,
    * not the one in `p`.
    * To call `p`'s methods, use `p.DI` explicitly, as in `p.DI.input(x)(i)` and `p.DI.output(x)`.
    * 
    * Examples:
    *   - Let `p` be a processor that sums its inputs.
    *     Given inputs 1.5, 2.0, and -0.7, `withTruncation(p)` outputs "3".
    *     (`p` receives 1, 2, and 0.)
    */
  def withTruncation(p: DynDP[Int]): DynDP[Double] = ???
  
  /**
    * Problem 2-2 (10 points): Counting inputs
    *
    * Implement `withCount(p)`, which turns a data processor into one that also counts its inputs.
    * The new processor passes each input to `p` unchanged, and outputs
    * `"The result of <n> inputs is: <the output of p>"`, where `<n>` is the number of inputs so far.
    * Use this exact format, even when `<n>` is 1.
    *
    * You may use `n.toString` and string concatenation (`+`).
    *
    * Examples:
    *   - Let `p` be a processor that sums its inputs.
    *     - Given no inputs, `withCount(p)` outputs "The result of 0 inputs is: 0".
    *     - Given inputs 10 and 20, `withCount(p)` outputs "The result of 2 inputs is: 30".
    *     - Given inputs 1.5, 2.0, and -0.7, `withCount(withTruncation(p))` outputs
    *       "The result of 3 inputs is: 3".
    */
  def withCount[I](p: DynDP[I]): DynDP[I] = ???
 