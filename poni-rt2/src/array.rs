use std::{mem::MaybeUninit, ops::Index, sync::atomic::{AtomicI64, AtomicU64, Ordering}};

use crate::object::ObjectHeader;

#[repr(C)]
pub struct ArrayHeader {
    header: ObjectHeader,
    /// PonieScript type id for the elements in the array. Used to simplify the amount
    /// of GC logic needed for different array types.
    typ: AtomicU64,
    /// Array capacity. Determined on array allocation and may not change.
    cap: i64,
    /// Array length. Dynamic, but may never go above the capacity.
    len: AtomicI64,
}

#[repr(C)]
pub struct Array<T> {
    header: ArrayHeader,
    elems: [MaybeUninit<T>],
}

impl<T> Array<T> {
    #[inline(always)]
    pub fn length(&self) -> i64 { self.header.len.load(Ordering::Relaxed) }
    #[inline(always)]
    pub fn capacity(&self) -> i64 { self.header.cap }

    #[inline]
    pub fn get(&self, idx: i64) -> &T {
        assert!(idx >= 0 && idx < self.length());
        // SAFETY: The length field may only refer to initialized objects.
        unsafe { self.elems[idx as usize].assume_init_ref() }
    }
}

impl<T> Index<i64> for Array<T> {
    type Output = T;

    fn index(&self, index: i64) -> &Self::Output {
        self.get(index)
    }
}