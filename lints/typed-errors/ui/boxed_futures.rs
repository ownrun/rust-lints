use std::future::Future;
use std::pin::Pin;

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub struct Value;

pub fn direct() -> Pin<Box<dyn Future<Output = Result<(), String>>>> {
    Box::pin(async { Ok(()) })
}

pub fn aliased(_: &str) -> BoxFuture<'_, Result<(), &str>> {
    Box::pin(async { Ok(()) })
}

pub fn unpinned() -> Box<dyn Future<Output = Result<(), String>> + Unpin> {
    Box::new(std::future::ready(Ok(())))
}

pub fn typed() -> BoxFuture<'static, Result<String, std::io::Error>> {
    Box::pin(async { Ok(String::new()) })
}

pub fn not_a_result() -> BoxFuture<'static, String> {
    Box::pin(async { String::new() })
}

pub trait Fixed {
    fn run(&self) -> BoxFuture<'_, Result<(), String>>;
}

impl Fixed for Value {
    fn run(&self) -> BoxFuture<'_, Result<(), String>> {
        Box::pin(async { Ok(()) })
    }
}

pub trait AssocError {
    type Error;

    fn run(&self) -> BoxFuture<'_, Result<(), Self::Error>>;
}

impl AssocError for Value {
    type Error = String;

    fn run(&self) -> BoxFuture<'_, Result<(), Self::Error>> {
        Box::pin(async { Ok(()) })
    }
}

pub trait FixedFuture {
    type Future: Future<Output = Result<(), String>>;

    fn call(&self) -> Self::Future;
}

impl FixedFuture for Value {
    type Future = BoxFuture<'static, Result<(), String>>;

    fn call(&self) -> Self::Future {
        Box::pin(async { Ok(()) })
    }
}

pub trait Service {
    type Error;
    type Future: Future<Output = Result<(), Self::Error>>;

    fn call(&self) -> Self::Future;
}

impl Service for Value {
    type Error = String;
    type Future = BoxFuture<'static, Result<(), String>>;

    fn call(&self) -> Self::Future {
        Box::pin(async { Ok(()) })
    }
}

fn main() {}
