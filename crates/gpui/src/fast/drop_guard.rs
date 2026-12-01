//! A stable-Rust implementation of `std::mem::DropGuard`.

use std::mem::ManuallyDrop;
use std::ops::{Deref, DerefMut};

pub(crate) struct DropGuard<T, F: FnOnce(T)> {
    inner: ManuallyDrop<T>,
    cleanup: ManuallyDrop<F>,
}

impl<T, F: FnOnce(T)> DropGuard<T, F> {
    pub(crate) fn new(inner: T, cleanup: F) -> Self {
        Self {
            inner: ManuallyDrop::new(inner),
            cleanup: ManuallyDrop::new(cleanup),
        }
    }
}

impl<T, F: FnOnce(T)> Deref for DropGuard<T, F> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.inner
    }
}

impl<T, F: FnOnce(T)> DerefMut for DropGuard<T, F> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.inner
    }
}

impl<T, F: FnOnce(T)> Drop for DropGuard<T, F> {
    fn drop(&mut self) {
        // SAFETY: both values are initialized and taken exactly once here.
        // Taking them prevents their automatic destruction from running again.
        let inner = unsafe { ManuallyDrop::take(&mut self.inner) };
        let cleanup = unsafe { ManuallyDrop::take(&mut self.cleanup) };
        cleanup(inner);
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    #[test]
    fn runs_cleanup_with_mutated_value() {
        let result = Cell::new(0);
        {
            let mut guard = super::DropGuard::new(1, |value| result.set(value));
            *guard += 1;
        }
        assert_eq!(result.get(), 2);
    }

    #[test]
    fn runs_cleanup_while_unwinding() {
        let result = Cell::new(0);
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = super::DropGuard::new(1, |value| result.set(value));
            panic!("test");
        }));
        assert_eq!(result.get(), 1);
    }
}
