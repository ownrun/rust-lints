use async_trait::async_trait;

pub struct Value;

#[async_trait]
pub trait Fixed {
    async fn run(&self) -> Result<(), String>;
}

#[async_trait]
impl Fixed for Value {
    async fn run(&self) -> Result<(), String> {
        Ok(())
    }
}

#[async_trait]
pub trait AssocError {
    type Error;

    async fn run(&self) -> Result<(), Self::Error>;
}

#[async_trait]
impl AssocError for Value {
    type Error = String;

    async fn run(&self) -> Result<(), Self::Error> {
        Ok(())
    }
}

#[async_trait]
pub trait Typed {
    async fn run(&self) -> Result<String, std::io::Error>;
}

fn main() {}
