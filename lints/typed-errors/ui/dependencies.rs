// aux-build:dependency.rs

extern crate dependency;

pub struct Value;

impl dependency::Fixed for Value {
    fn run(&self) -> Result<(), String> {
        Ok(())
    }
}

dependency::dependency_fn!(from_dependency_macro);
dependency::dependency_boxed_fn!(boxed_from_dependency_macro);

macro_rules! local_fn {
    ($name:ident) => {
        pub fn $name() -> Result<(), String> {
            Ok(())
        }
    };
}

local_fn!(from_local_macro);

fn main() {}
