//! Haskell-style `Functor` / `Applicative` / `Monad` hierarchy for Rust.
//!
//! The container is modeled by the [`Container`] GAT: `Of<U>` is the same
//! container holding `U`. [`Functor`] pins `Of<A> = Self`, so the container
//! applied to its own element type is itself.
//!
//! [`Join`] (flatten) is the primitive; [`FlatMap`] (bind) defaults to
//! `join . map` in its blanket impl, and a container with its own `bind`
//! specializes that impl. [`Monad`] is the empty combination of [`Applicative`]
//! and [`FlatMap`].
//!
//! Nightly is required for `#![feature(specialization)]`.

#![feature(specialization)]

/// A type constructor: `Of<U>` is the same container holding `U`.
pub trait Container {
  type Of<U>;
}

/// `Functor`: map over the element type.
///
/// `Of<A> = Self` requires the container applied to its own element type to be
/// itself.
pub trait Functor<A>: Container<Of<A> = Self> {
  fn map<U, F: FnMut(A) -> U>(self, f: F) -> Self::Of<U>
  where
    Self: Sized;
}

/// `Pure`: lift a value into the container.
pub trait Pure<A> {
  fn pure(value: A) -> Self
  where
    Self: Sized;
}

/// `Apply`: apply a container of functions to a container of values.
pub trait Apply<A>: Functor<A> {
  fn ap<U, F: Fn(A) -> U>(func: Self::Of<F>, value: Self) -> Self::Of<U>
  where
    Self: Sized;
}

/// `Applicative`: `Apply` + `Pure`.
pub trait Applicative<A>: Apply<A> + Pure<A> {}

impl<C, A> Applicative<A> for C where C: Apply<A> + Pure<A> {}

/// `FlatMap`: bind a container-producing function over the elements.
pub trait FlatMap<A>: Functor<A> {
  fn bind<U, F: FnMut(A) -> Self::Of<U>>(self, f: F) -> Self::Of<U>
  where
    Self: Sized;
}

/// `Join`: flatten a nested container.
pub trait Join<A>: Functor<A> {
  fn join<U>(nested: Self::Of<Self::Of<U>>) -> Self::Of<U>
  where
    Self: Sized;
}

/// `bind` defaults to `join . map`. Containers with a direct `bind`, like
/// `Vec`, specialize this impl.
impl<C, A> FlatMap<A> for C
where
  C: Join<A>,
{
  default fn bind<U, F: FnMut(A) -> Self::Of<U>>(self, f: F) -> Self::Of<U>
  where
    Self: Sized,
  {
    <C as Join<A>>::join::<U>(self.map(f))
  }
}

/// `Monad`: `Applicative` + `FlatMap`.
pub trait Monad<A>: Applicative<A> + FlatMap<A> {}

impl<C, A> Monad<A> for C where C: Applicative<A> + FlatMap<A> {}

/// Method-call syntax for [`Pure`]: `42.pure::<Option<_>>()`.
///
/// The container has to be named at the call site: the expected result type
/// pins `M::Of<U>`, and that projection cannot be inverted to `M`.
pub trait PureExt {
  fn pure<M: Monad<Self>>(self) -> M
  where
    Self: Sized;
}

impl<T> PureExt for T {
  fn pure<M: Monad<Self>>(self) -> M {
    <M as Pure<Self>>::pure(self)
  }
}

mod impls;
