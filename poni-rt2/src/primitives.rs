use crate::abi;

pub type Int = i64;
pub type Float = f32;

pub trait Primitive : abi::AsScript {}

// impl<'a, T: 'static + Primitive + Copy> abi::AsArg<'a> for T {
//     type ArgTy = Self;

//     fn from(arg: &'a Self::ArgTy) -> Self {
//         *arg
//     }
// }

impl abi::AsScript for Int {
    const TYPE_NAME: &'static str = "int";
}

impl<'a> abi::AsArg<'a> for Int {
    type ArgTy = Self;

    fn from(arg: &'a Self::ArgTy) -> Self {
        *arg
    }
}