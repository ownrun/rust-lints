//! Breaks both rules on purpose, so Dylint is expected to fail here.

pub fn untyped_error() -> Result<(), String> {
    for _ in 0..1 {}
    Ok(())
}
