//! Breaks every rule on purpose, so Dylint is expected to fail here.

pub fn untyped_error() -> Result<(), String> {
    for _ in 0..1 {}
    println!("bare");
    Ok(())
}

pub fn error_text(err: &std::io::Error) -> bool {
    err.to_string().contains("denied")
}
