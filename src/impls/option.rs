use crate::{Apply, Container, Functor, Join, Pure};

impl<T> Container for Option<T> {
  type Of<U> = Option<U>;
}

impl<T> Functor<T> for Option<T> {
  fn map<U, F: FnMut(T) -> U>(self, f: F) -> Option<U> {
    self.map(f)
  }
}

impl<T> Pure<T> for Option<T> {
  fn pure(value: T) -> Self {
    Some(value)
  }
}

impl<T> Apply<T> for Option<T> {
  fn ap<U, F: Fn(T) -> U>(func: Option<F>, value: Self) -> Option<U> {
    match (func, value) {
      (Some(f), Some(v)) => Some(f(v)),
      _ => None,
    }
  }
}

impl<T> Join<T> for Option<T> {
  fn join<U>(nested: Option<Option<U>>) -> Option<U> {
    nested.flatten()
  }
}
