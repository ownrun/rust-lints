use std::println as say;

macro_rules! pass_through {
    ($($body:tt)*) => { $($body)* };
}

macro_rules! generated {
    () => {
        println!("written in a macro definition")
    };
}

mod custom {
    macro_rules! println {
        ($text:literal) => {
            let _ = $text;
        };
    }
    pub(crate) use println;
}

fn shadowed() {
    use custom::println;
    println!("another macro with the same name");
}

fn main() {
    println!("bare");
    say!("renamed");
    pass_through! { println!("nested in another macro's arguments"); }
    let closure = || println!("in a closure");
    closure();

    std::println!("qualified");
    ::std::println!("qualified from the root");
    eprintln!("not configured");
    // println!("comment");
    let _text = "println!()";
    generated!();
    shadowed();
}
