use std::sync::atomic::AtomicU64;

/// Header at the beginning of every heap-allocated PonieScript object.
/// Contains the object tag (which is used for virtual dispatch), plus
/// bits representing its current state in the GC.
pub struct ObjectHeader {
    _bits: AtomicU64,
}

/// Indicates the PonieScript type id for a given type.
pub trait AsType {
    const TYPE: i64;
}