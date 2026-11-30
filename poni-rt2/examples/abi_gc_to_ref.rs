#![allow(unused)]

use poni_rt2::abi;
use poni_rt2::gc::*;

struct MyClass {}
unsafe impl abi::HasHeader for MyClass {}
impl Trace for MyClass {
    fn visit(&self, _collector: &mut Collector) {}
}

impl abi::AsScript for MyClass { const TYPE_NAME: &'static str = "MyClass"; }

fn example_function(me: &MyClass) {

}

fn example_function_abi(gc: Gc<MyClass>) {
    example_function(<&MyClass as abi::AsArg>::from_abi(&gc));
}

fn main() {}