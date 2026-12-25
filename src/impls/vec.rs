use crate::{Apply, Container, FlatMap, Functor, Join, Pure};

impl<T> Container for Vec<T> {
  type Of<U> = Vec<U>;
}

impl<T> Functor<T> for Vec<T> {
  fn map<U, F: FnMut(T) -> U>(self, f: F) -> Vec<U> {
    self.into_iter().map(f).collect()
  }
}

impl<T> Pure<T> for Vec<T> {
  fn pure(value: T) -> Self {
    vec![value]
  }
}

impl<T: Clone> Apply<T> for Vec<T> {
  fn ap<U, F: Fn(T) -> U>(func: Vec<F>, value: Self) -> Vec<U> {
    func
      .into_iter()
      .flat_map(|f| value.iter().cloned().map(move |v| f(v)))
      .collect()
  }
}

impl<T> Join<T> for Vec<T> {
  fn join<U>(nested: Vec<Vec<U>>) -> Vec<U> {
    nested.into_iter().flatten().collect()
  }
}

impl<T> FlatMap<T> for Vec<T> {
  fn bind<U, F: FnMut(T) -> Vec<U>>(self, f: F) -> Vec<U> {
    self.into_iter().flat_map(f).collect()
  }
}
