use std::sync::atomic::{AtomicPtr, Ordering};

use crate::abi;

pub struct Collector {

}

impl Collector {
    pub unsafe fn mark(&mut self, _ptr: *mut u64) {
        todo!()
    }
}

/// Trait for objects that can be traced by the GC. Must notify the GC of
/// *every* pointer present in the object, so that it will remain alive.
/// 
/// Usually implemented through #[derive(Trace)].
pub trait Trace {
    fn visit(&self, collector: &mut Collector);
}

pub struct Gc<T: abi::HasHeader + Trace> {
    inner: AtomicPtr<T>
}

impl<T: abi::HasHeader + Trace> Gc<T> {
    #[inline(always)]
    pub fn get_inner(&self) -> &T {
        // SAFETY: It is not valid to construct a garbage-collected pointer
        // to invalid memory.
        //
        // As such, we can always get the inner pointer.
        unsafe { &*self.inner.load(Ordering::Relaxed) }
    }
}

impl<T: abi::HasHeader + Trace> AsRef<T> for Gc<T> {
    #[inline(always)]
    fn as_ref(&self) -> &T {
        self.get_inner()
    }
}

impl<T: abi::HasHeader + Trace + abi::AsScript> abi::AsScript for Gc<T> {
    const TYPE_NAME: &'static str = T::TYPE_NAME;
}

impl<'a, T: abi::HasHeader + Trace + abi::AsScript> abi::AsArg<'a> for &'a T {
    type ArgTy = Gc<T>;

    fn from_abi(arg: &'a Self::ArgTy) -> &'a T {
        arg.get_inner()
    }
}

impl<T: abi::HasHeader + Trace> Trace for Gc<T> {
    fn visit(&self, collector: &mut Collector) {
        // SAFETY: An invariant of Gc<> is that it is only allowed to point to objects that
        // are still alive, and that are garbage-collected objects. Such objects are always
        // safe to mark.
        unsafe { collector.mark(self.inner.load(Ordering::Relaxed) as _); }
    }
}
