// compile-flags: --test
#[test]
fn wording() {
    let err = std::io::Error::other("disk full");
    assert!(err.to_string().contains("disk full"));
}
