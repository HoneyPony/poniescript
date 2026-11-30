use poni_rt_macros::Trace;
use poni_rt2::{abi::HasHeader, gc::Gc};

struct Untraceable {
    x: i32,
    y: f32,
    z: u64,
}

#[derive(Trace)]
struct MyClass {
    next: Gc<MyClass>,
    #[opaque] untrace: Untraceable,
}

unsafe impl HasHeader for MyClass {}

fn main() {

}