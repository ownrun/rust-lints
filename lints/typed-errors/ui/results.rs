type Message = String;
type Outcome<T> = Result<T, Message>;

fn private() -> Outcome<u8> {
    Ok(1)
}

pub async fn borrowed() -> Result<(), &'static str> {
    Ok(())
}

pub trait Service {
    fn run(&self) -> Result<(), ()>;
}

pub struct Value;

impl TryFrom<u8> for Value {
    type Error = &'static str;

    fn try_from(_: u8) -> Result<Self, Self::Error> {
        Ok(Self)
    }
}

impl Value {
    pub fn nested(&self) -> Option<Result<(), String>> {
        None
    }
}

pub fn typed() -> Result<String, std::io::Error> {
    Ok(String::new())
}

pub fn generic<E>() -> Result<(), E> {
    Ok(())
}

mod custom {
    pub struct Result<T, E>(pub T, pub E);
}

pub fn unrelated() -> custom::Result<(), String> {
    custom::Result((), String::new())
}

pub fn impl_future() -> impl Future<Output = Result<(), String>> {
    async { Ok(()) }
}

fn main() {
    drop(private());
}
