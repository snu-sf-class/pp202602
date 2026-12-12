/// !!! YOUR SOLUTION DOES NOT GO HERE !!!
/// This file is not graded. Write your solution in `src/main/scala/Main.scala`.

package pp202602.final2

import scala.language.implicitConversions

// `DataProcessor` from the lecture, generalized to take inputs of any type `I` instead of `String`.
trait DataProcessor[D, I]:
  extension (d: D)
    def input(i: I): D
    def output: String

trait dyn[S[_]]:
  type Data
  val * : Data
  given DI: S[Data]

object dyn {
  implicit
  def apply[S[_], D](d: D)(implicit i: S[D]): dyn[S] = new {
    type Data = D
    val * = d
    val DI = i
  }
}

type curry1[F[_, _], A1] = ([X] =>> F[X, A1])

type DynDP[I] = dyn[curry1[DataProcessor, I]]
