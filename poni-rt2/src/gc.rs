use std::sync::atomic::{AtomicPtr, Ordering};

use crate::abi;

pub struct Gc<T: abi::HasHeader> {
    inner: AtomicPtr<T>
}

impl<T: abi::HasHeader> Gc<T> {
    #[inline(always)]
    pub fn get_inner(&self) -> &T {
        // SAFETY: It is not valid to construct a garbage-collected pointer
        // to invalid memory.
        //
        // As such, we can always get the inner pointer.
        unsafe { &*self.inner.load(Ordering::Relaxed) }
    }
}

impl<T: abi::HasHeader> AsRef<T> for Gc<T> {
    #[inline(always)]
    fn as_ref(&self) -> &T {
        self.get_inner()
    }
}

impl<T: abi::HasHeader + abi::AsScript> abi::AsScript for Gc<T> {
    const TYPE_NAME: &'static str = T::TYPE_NAME;
}

impl<'a, T: abi::HasHeader + abi::AsScript> abi::AsArg<'a> for &'a T {
    type ArgTy = Gc<T>;

    fn from_abi(arg: &'a Self::ArgTy) -> &'a T {
        arg.get_inner()
    }
}
