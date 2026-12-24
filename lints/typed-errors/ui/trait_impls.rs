#![expect(async_fn_in_trait)]

use std::str::FromStr;

pub struct Value;

pub trait Fixed {
    fn owned(&self) -> Result<(), String>;
    fn borrowed(&self) -> Result<(), &'static str>;
    fn elided(&self) -> Result<(), &str>;
    fn unit(&self) -> Result<(), ()>;
    fn wrapped(&self) -> Option<Result<(), String>>;
    async fn async_owned(&self) -> Result<(), String>;
}

impl Fixed for Value {
    fn owned(&self) -> Result<(), String> {
        Ok(())
    }

    fn borrowed(&self) -> Result<(), &'static str> {
        Ok(())
    }

    fn elided(&self) -> Result<(), &str> {
        Ok(())
    }

    fn unit(&self) -> Result<(), ()> {
        Ok(())
    }

    fn wrapped(&self) -> Option<Result<(), String>> {
        None
    }

    async fn async_owned(&self) -> Result<(), String> {
        Ok(())
    }
}

pub trait Base {
    type Error;
}

pub trait FixedSuper: Base<Error = String> {
    fn super_err(&self) -> Result<(), Self::Error>;
}

impl Base for Value {
    type Error = String;
}

impl FixedSuper for Value {
    fn super_err(&self) -> Result<(), Self::Error> {
        Ok(())
    }
}

pub trait AssocError {
    type Error;

    fn run(&self) -> Result<(), Self::Error>;
    async fn async_run(&self) -> Result<(), Self::Error>;
}

impl AssocError for Value {
    type Error = String;

    fn run(&self) -> Result<(), Self::Error> {
        Ok(())
    }

    async fn async_run(&self) -> Result<(), Self::Error> {
        Ok(())
    }
}

pub trait GenericError<E> {
    fn produce(&self) -> Result<(), E>;
}

impl GenericError<&'static str> for Value {
    fn produce(&self) -> Result<(), &'static str> {
        Ok(())
    }
}

pub trait AssocReturn {
    type Output;

    fn call(&self) -> Self::Output;
}

impl AssocReturn for Value {
    type Output = Result<(), ()>;

    fn call(&self) -> Self::Output {
        Ok(())
    }
}

pub trait OuterFixed {
    type Ok;

    fn nested(&self) -> Result<Self::Ok, ()>;
}

impl OuterFixed for Value {
    type Ok = Result<(), String>;

    fn nested(&self) -> Result<Self::Ok, ()> {
        Ok(Ok(()))
    }
}

impl FromStr for Value {
    type Err = String;

    fn from_str(_: &str) -> Result<Self, Self::Err> {
        Ok(Self)
    }
}

pub struct Typed;

impl AssocError for Typed {
    type Error = std::io::Error;

    fn run(&self) -> Result<(), Self::Error> {
        Ok(())
    }

    async fn async_run(&self) -> Result<(), Self::Error> {
        Ok(())
    }
}

fn main() {}
