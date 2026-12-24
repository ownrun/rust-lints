// Cargo caps lints in dependencies the same way.
// compile-flags: --cap-lints=allow

pub trait Fixed {
    fn run(&self) -> Result<(), String>;
}

#[macro_export]
macro_rules! dependency_fn {
    ($name:ident) => {
        pub fn $name() -> Result<(), String> {
            Ok(())
        }
    };
}
