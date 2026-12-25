# hast

Haskell-style `Functor` / `Applicative` / `Monad` hierarchy for Rust, on
nightly (`#![feature(specialization)]`).

## Design

- `Container` — GAT `Of<U>`: the same container holding `U`.
- `Functor<A>: Container<Of<A> = Self>` — `map`; the bound requires the
  container applied to its own element type to be itself.
- `Pure<A>` — `pure`.
- `Apply<A>` — `ap`; `Applicative<A>: Apply<A> + Pure<A>` with a blanket impl.
- `Join<A>` — `join` (flatten), the primitive.
- `FlatMap<A>` — `bind`, defaulted to `join . map` by the blanket impl
  `impl<C: Join<A>, A> FlatMap<A> for C`; containers with a direct `bind`
  specialize that impl (`Vec`).
- `Monad<A>: Applicative<A> + FlatMap<A>` — blanket impl.
- `PureExt` — `42.pure::<Option<_>>()`.

## Usage

```rust
use hast::{FlatMap, PureExt};

let bound: Option<String> = Some(42).bind(|n| Some(n.to_string()));
let vec: Vec<String> = vec![1, 2].bind(|n| vec![n.to_string()]);
let pure: Option<String> = 42.pure::<Option<_>>().bind(|n| Some(n.to_string()));
```

## Caveats

- `42.pure().bind(...)` cannot infer the container from the result annotation:
  the annotation pins `M::Of<U>`, and that projection cannot be inverted to
  `M`. Name the container (`42.pure::<Option<_>>()`) or annotate the result of
  `pure` directly (`let x: Option<i32> = 42.pure();`).
- Two blanket `Monad` impls (one over `FlatMap`, one over `Join`) overlap
  (`E0119`); specialization cannot order their incomparable bounds. Symmetric
  defaults (`FlatMap` from `Join` and `Join` from `FlatMap`) hit an `E0391`
  cycle.
- Full `specialization` is needed; `min_specialization` rejects the `Vec` impl
  (`cannot specialize on trait Clone`, `repeats parameter T`).
- The derived `bind` is a `default fn` in a normal impl; `default impl` did not
  work.
