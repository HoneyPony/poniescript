use std::sync::atomic::{AtomicI64, AtomicU32, Ordering};

use crate::{abi, gc};

pub type Int = i64;
pub type Float = f32;

#[repr(transparent)]
#[derive(Default)]
pub struct SharedInt { inner: AtomicI64 }
#[repr(transparent)]
#[derive(Default)]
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

impl Clone for SharedInt {
    #[inline(always)]
    fn clone(&self) -> Self {
        Self::new(self.get())
    }
}

impl From<Int> for SharedInt {
    fn from(value: Int) -> Self {
        Self::new(value)
    }
}

impl From<SharedInt> for Int {
    fn from(value: SharedInt) -> Self {
        value.get()
    }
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

impl Clone for SharedFloat {
    #[inline(always)]
    fn clone(&self) -> Self {
        Self::new(self.get())
    }
}

impl From<Float> for SharedFloat {
    fn from(value: Float) -> Self {
        Self::new(value)
    }
}

impl From<SharedFloat> for Float {
    fn from(value: SharedFloat) -> Self {
        value.get()
    }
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
            fn from_abi(arg: &'a Self::ArgTy) -> Self { arg.clone() }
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
    ($(#[$meta:meta])* $name:ident($ty:ty, $from_ty:ty) { $($field:ident),+ } @ $script_ty:literal) => {
        $(#[$meta])*
        #[derive(Clone, Default)]
        #[repr(C)]
        pub struct $name {
            $(pub $field: $ty),+
        }

        impl $name {
            pub fn new($($field: $from_ty),+) -> Self {
                Self { $($field: $field.into()),+ }
            }

            pub fn zero() -> Self {
                Self { $($field: (0 as $from_ty).into()),+ }
            }
        }

        impl From<($(substitute!($field, $from_ty),)+)> for $name {
            fn from(($($field,)+): ($(substitute!($field, $from_ty),)+)) -> Self {
                Self { $($field: $field.into()),+ }
            }
        }

        impl From<$name> for ($(substitute!($field, $from_ty),)+) {
            fn from(v: $name) -> Self {
                ($(v.$field.into(),)+)
            }
        }

        primitive!($name, $script_ty);
    }
}

vector!(#[derive(Copy)] Vec2(Float, Float) { x, y } @ "vec2");
vector!(#[derive(Copy)] Vec3(Float, Float) { x, y, z } @ "vec3");
vector!(#[derive(Copy)] Vec4(Float, Float) { x, y, z, w } @ "vec4");
vector!(#[derive(Copy)] Vec2i(Int, Int) { x, y } @ "vec2i");
vector!(#[derive(Copy)] Vec3i(Int, Int) { x, y, z } @ "vec3i");
vector!(#[derive(Copy)] Vec4i(Int, Int) { x, y, z, w } @ "vec4i");

vector!(SharedVec2(SharedFloat, Float) { x, y } @ "vec2");
vector!(SharedVec3(SharedFloat, Float) { x, y, z } @ "vec3");
vector!(SharedVec4(SharedFloat, Float) { x, y, z, w } @ "vec4");
vector!(SharedVec2i(SharedInt, Int) { x, y } @ "vec2i");
vector!(SharedVec3i(SharedInt, Int) { x, y, z } @ "vec3i");
vector!(SharedVec4i(SharedInt, Int) { x, y, z, w } @ "vec4i");

#[cfg(test)]
mod tests {
    #[test]
    fn vector_basics() {
        use crate::primitives::*;

        let v: Vec2i = (1, 2).into();
        assert_eq!(v.x, 1);
        assert_eq!(v.y, 2);


    }

    #[test]
    fn shared_vec() {
        use crate::primitives::*;

        let v: SharedVec2i = (1, 2).into();
        v.x.set(20);
        assert_eq!(v.x.get(), 20);
        assert_eq!(v.y.get(), 2);

        let tup: (Int, Int) = v.into();
        assert_eq!(tup, (20, 2));
    }
}