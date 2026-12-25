use hast::{Apply, FlatMap, Functor, Join, Monad, Pure, PureExt};

#[test]
fn option_join_only() {
  let bound: Option<String> = Some(42).bind(|n| Some(n.to_string()));
  assert_eq!(bound, Some("42".to_string()));

  let joined: Option<i32> =
    <Option<i32> as Join<i32>>::join::<i32>(Some(Some(42)));
  assert_eq!(joined, Some(42));
}

#[test]
fn vec_direct_flat_map() {
  let bound: Vec<String> = vec![1, 2].bind(|n| vec![n.to_string()]);
  assert_eq!(bound, vec!["1".to_string(), "2".to_string()]);

  let joined: Vec<i32> =
    <Vec<i32> as Join<i32>>::join::<i32>(vec![vec![1, 2], vec![3]]);
  assert_eq!(joined, vec![1, 2, 3]);
}

#[test]
fn functor_and_apply() {
  let mapped: Option<i32> =
    <Option<i32> as Functor<i32>>::map(Some(1), |n| n + 1);
  assert_eq!(mapped, Some(2));

  let applied: Option<i32> =
    <Option<i32> as Apply<i32>>::ap(Some(|n: i32| n + 1), Some(41));
  assert_eq!(applied, Some(42));

  let funcs: Vec<fn(i32) -> i32> = vec![|n| n + 1, |n| n * 2];
  let applied: Vec<i32> = <Vec<i32> as Apply<i32>>::ap(funcs, vec![1, 2]);
  assert_eq!(applied, vec![2, 3, 2, 4]);
}

#[test]
fn pure_with_turbofish() {
  let c: Option<i32> = 42.pure();
  assert_eq!(c, Some(42));

  let d: Option<String> = 42.pure::<Option<_>>().bind(|n| Some(n.to_string()));
  assert_eq!(d, Some("42".to_string()));

  let g: Vec<String> = 42.pure::<Vec<_>>().bind(|n| vec![n.to_string()]);
  assert_eq!(g, vec!["42".to_string()]);
}

#[test]
fn monad_bound_holds() {
  fn chain<M: Monad<i32>>(x: i32) -> M {
    <M as Pure<i32>>::pure(x)
  }

  let o: Option<i32> = chain(42);
  let v: Vec<i32> = chain(42);
  assert_eq!(o, Some(42));
  assert_eq!(v, vec![42]);
}
