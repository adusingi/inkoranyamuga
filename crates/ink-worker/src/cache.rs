//! The dictionary of one isolate, loaded at most once when loads succeed.
//!
//! Rules:
//! - Only a finished value is stored. A load that fails, or that stops
//!   because its request was cancelled, stores nothing; the next request
//!   loads again.
//! - Each request does its own I/O. Workers forbid I/O on behalf of another
//!   request, so two requests never share a pending load: when they come at
//!   the same time, both query D1. The second to get its rows takes the
//!   value of the first and skips the build. A build has no `await`, so
//!   two builds never run at the same time.
//! - A stored value stays until the isolate ends. A new data version
//!   reaches an isolate when the isolate is new (a deploy starts new ones).

use std::cell::RefCell;
use std::future::Future;
use std::rc::Rc;

/// A handle to one cache; clones share it.
pub struct Cache<T>(Rc<RefCell<Option<Rc<T>>>>);

impl<T> Clone for Cache<T> {
    fn clone(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}

impl<T> Default for Cache<T> {
    fn default() -> Self {
        Self(Rc::new(RefCell::new(None)))
    }
}

impl<T> Cache<T> {
    /// The stored value.
    pub fn get(&self) -> Option<Rc<T>> {
        self.0.borrow().clone()
    }

    /// The stored value, or a new one: `fetch` (the I/O of this request),
    /// then `build` (CPU only), then store it.
    ///
    /// # Errors
    ///
    /// The error of `fetch` or `build`; nothing is stored then.
    pub async fn get_or_load<R, E, Fut>(
        &self,
        fetch: impl FnOnce() -> Fut,
        build: impl FnOnce(R) -> Result<T, E>,
    ) -> Result<Rc<T>, E>
    where
        Fut: Future<Output = Result<R, E>>,
    {
        if let Some(value) = self.get() {
            return Ok(value);
        }
        let raw = fetch().await?;
        // Another request may have finished its load while this one waited.
        if let Some(value) = self.get() {
            return Ok(value);
        }
        let value = Rc::new(build(raw)?);
        *self.0.borrow_mut() = Some(Rc::clone(&value));
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::pin::{Pin, pin};
    use std::task::{Context, Poll, Waker};

    use super::*;

    /// The result that opens a gate.
    type Opener = Rc<Cell<Option<Result<u32, &'static str>>>>;

    /// A future that waits until its gate opens, then gives the value.
    struct Gate(Opener);

    impl Future for Gate {
        type Output = Result<u32, &'static str>;
        fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Self::Output> {
            self.0.take().map_or(Poll::Pending, Poll::Ready)
        }
    }

    fn gate() -> (Opener, Gate) {
        let cell = Rc::new(Cell::new(None));
        (Rc::clone(&cell), Gate(cell))
    }

    fn poll<F: Future>(future: Pin<&mut F>) -> Poll<F::Output> {
        future.poll(&mut Context::from_waker(Waker::noop()))
    }

    fn now<F: Future>(future: F) -> F::Output {
        match poll(pin!(future)) {
            Poll::Ready(out) => out,
            Poll::Pending => panic!("the future waits"),
        }
    }

    fn ok(n: u32) -> std::future::Ready<Result<u32, &'static str>> {
        std::future::ready(Ok(n))
    }

    #[test]
    fn a_failed_fetch_or_build_is_not_stored() {
        let cache = Cache::<u32>::default();
        let failed = now(cache.get_or_load(|| std::future::ready(Err("d1")), Ok));
        assert_eq!(failed, Err("d1"));
        let failed = now(cache.get_or_load(|| ok(1), |_| Err("bad text")));
        assert_eq!(failed, Err("bad text"));
        assert!(cache.get().is_none());
        assert_eq!(now(cache.get_or_load(|| ok(7), Ok)).map(|v| *v), Ok(7));
        // Stored: no fetch the next time.
        let again = now(cache.get_or_load(
            || -> std::future::Ready<Result<u32, &'static str>> { panic!("fetched again") },
            Ok,
        ));
        assert_eq!(again.map(|v| *v), Ok(7));
    }

    #[test]
    fn a_cancelled_load_stores_nothing() {
        let cache = Cache::<u32>::default();
        let (_open, waiting) = gate();
        {
            let mut load = pin!(cache.get_or_load(|| waiting, Ok));
            assert!(poll(load.as_mut()).is_pending());
            // The request ends here: its future is dropped.
        }
        assert!(cache.get().is_none());
        assert_eq!(now(cache.get_or_load(|| ok(3), Ok)).map(|v| *v), Ok(3));
    }

    #[test]
    fn two_loads_at_once_build_once_and_agree() {
        let cache = Cache::<u32>::default();
        let builds = Cell::new(0);
        let build = |n| {
            builds.set(builds.get() + 1);
            Ok(n)
        };
        let ((open_a, gate_a), (open_b, gate_b)) = (gate(), gate());
        let mut a = pin!(cache.get_or_load(|| gate_a, build));
        let mut b = pin!(cache.get_or_load(|| gate_b, build));
        assert!(poll(a.as_mut()).is_pending());
        assert!(poll(b.as_mut()).is_pending());
        open_b.set(Some(Ok(2)));
        let Poll::Ready(Ok(from_b)) = poll(b.as_mut()) else {
            panic!("b did not finish");
        };
        open_a.set(Some(Ok(1)));
        let Poll::Ready(Ok(from_a)) = poll(a.as_mut()) else {
            panic!("a did not finish");
        };
        assert!(Rc::ptr_eq(&from_a, &from_b));
        assert_eq!((*from_a, builds.get()), (2, 1));
    }

    #[test]
    fn a_failed_load_beside_a_good_one_does_not_hurt_it() {
        let cache = Cache::<u32>::default();
        let ((open_a, gate_a), (open_b, gate_b)) = (gate(), gate());
        let mut a = pin!(cache.get_or_load(|| gate_a, Ok));
        let mut b = pin!(cache.get_or_load(|| gate_b, Ok));
        assert!(poll(a.as_mut()).is_pending() && poll(b.as_mut()).is_pending());
        open_a.set(Some(Err("d1")));
        assert_eq!(poll(a.as_mut()), Poll::Ready(Err("d1")));
        open_b.set(Some(Ok(5)));
        assert!(matches!(poll(b.as_mut()), Poll::Ready(Ok(v)) if *v == 5));
        assert_eq!(cache.get().map(|v| *v), Some(5));
    }
}
