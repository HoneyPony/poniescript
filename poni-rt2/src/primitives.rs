use std::sync::atomic::{AtomicI64, AtomicU32, Ordering};

use crate::{abi, gc};

pub type Int = i64;
pub type Float = f32;

#[repr(transparent)]
pub struct SharedInt { inner: AtomicI64 }
#[repr(transparent)]
pub struct SharedFloat { inner: AtomicU32 }

impl SharedInt {
    pub const fn new(value: Int) -> Self {
        Self { inner: AtomicI64::new(value) }
    }

    #[inline(always)]
    pub fn get(&self) -> Int { self.inner.load(Ordering::Relaxed) }
    #[inline(always)]
    pub fn set(&self, value: Int) { self.inner.store(value, Ordering::Relaxed); }
}

impl SharedFloat {
    pub const fn new(value: Float) -> Self {
        Self { inner: AtomicU32::new(value.to_bits()) }
    }

    #[inline(always)]
    pub fn get(&self) -> Float { Float::from_bits(self.inner.load(Ordering::Relaxed)) }
    #[inline(always)]
    pub fn set(&self, value: Float) { self.inner.store(value.to_bits(), Ordering::Relaxed); }
}

pub trait Primitive : abi::AsScript {}

// impl<'a, T: Primitive + Copy> abi::AsArg<'a> for T {
//     type ArgTy = Self;

//     fn from(arg: &'a Self::ArgTy) -> Self {
//         *arg
//     }
// }

macro_rules! primitive {
    ($ty:ty, $script_ty:expr) => {
        impl abi::AsScript for $ty {
            const TYPE_NAME: &'static str = $script_ty;
        }

        impl<'a> abi::AsArg<'a> for $ty {
            type ArgTy = Self;

            #[inline(always)]
            fn from_abi(arg: &'a Self::ArgTy) -> Self { *arg }
        }

        impl abi::AsReturn for $ty {
            type ReturnTy = Self;

            #[inline(always)]
            fn to_abi(self) -> Self::ReturnTy { self }
        }

        impl gc::Trace for $ty {
            // Garbage collection for primitives is a no-op.
            fn visit(&self, _collector: &mut gc::Collector) {}
        }
    };
}

primitive!(Int, "int");
primitive!(Float, "float");

macro_rules! substitute {
    ($_rep:ident, $ty:ty) => { $ty }
}

macro_rules! vector {
    ($name:ident($ty:ty) { $($field:ident),+ } @ $script_ty:literal) => {
        #[derive(Clone, Copy, Default)]
        #[repr(C)]
        struct $name {
            $(pub $field: $ty),+
        }

        impl From<($(substitute!($field, $ty),)+)> for $name {
            fn from(($($field,)+): ($(substitute!($field, $ty),)+)) -> Self {
                Self { $($field),+ }
            }
        }

        impl From<$name> for ($(substitute!($field, $ty),)+) {
            fn from(v: $name) -> Self {
                ($(v.$field,)+)
            }
        }

        primitive!($name, $script_ty);
    }
}

vector!(Vec2(Float) { x, y } @ "vec2");
vector!(Vec3(Float) { x, y, z } @ "vec3");
vector!(Vec4(Float) { x, y, z, w } @ "vec4");
vector!(Vec2i(Int) { x, y } @ "vec2i");
vector!(Vec3i(Int) { x, y, z } @ "vec3i");
vector!(Vec4i(Int) { x, y, z, w } @ "vec4i");

vector!(SharedVec2(Float) { x, y } @ "vec2");
vector!(SharedVec3(Float) { x, y, z } @ "vec3");
vector!(SharedVec4(Float) { x, y, z, w } @ "vec4");
vector!(SharedVec2i(Int) { x, y } @ "vec2i");
vector!(SharedVec3i(Int) { x, y, z } @ "vec3i");
vector!(SharedVec4i(Int) { x, y, z, w } @ "vec4i");

#[cfg(test)]
mod tests {
    #[test]
    fn vector_basics() {
        use crate::primitives::*;

        let v: Vec2i = (1, 2).into();
        assert_eq!(v.x, 1);
        assert_eq!(v.y, 2);


    }
}