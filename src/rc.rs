use std::marker::PhantomData;
use std::ops::Deref;
use std::ptr::NonNull;
use crate::cell::Cell;

struct RcInner<T> {
    value: T,
    ref_count: Cell<usize>,
}

pub struct Rc<T> {
    inner: NonNull<RcInner<T>>,
    _marker: PhantomData<RcInner<T>>
}

impl<T> Rc<T> {
    pub fn new(value: T) -> Self<T> {
        let inner = Box::new(RcInner {
            value,
            ref_count: Cell::new(1),
        });
        Self {
            // SAFETY: Box doesn't give us a null pointer
            inner: unsafe { NonNull::new_unchecked(Box::into_raw(inner)) },
            _marker: PhantomData,
        }
    }
}

impl<T> Clone for Rc<T> {
    fn clone(&self) -> Self {
        let inner = unsafe { self.inner.as_ref() };
        let count = inner.ref_count.get();
        inner.ref_count.set(count + 1);
        Self { inner: self.inner, _marker: PhantomData }
    }
}

impl<T> Deref for Rc<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        // SAFETY: self.inner is a Box that is only deallocated when the last Rc goes away.
        // We have an Rc, therefore the box has not been deallocated.
        &unsafe { self.inner.as_ref() }.value
    }
}

impl<T> Drop for Rc<T> {
    fn drop(&mut self) {
        let inner = unsafe { self.inner.as_ref() };
        let count = inner.ref_count.get();
        if count == 1 {
            // SAFETY: we are the only Rc left and we are being dropped
            let _ = unsafe { Box::from_raw(self.inner.as_ptr()) };
        } else {
            // there are other Rcs, so don't drop the box
            inner.ref_count.set(count - 1);
        }
    }
}
