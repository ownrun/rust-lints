macro_rules! generated {
    () => {
        for _ in 0..1 {}
    };
}

fn main() {
    let mut values = [1, 2].into_iter();
    for n in 0..3 {
        while values.next().is_some() {
            println!("{n}");
        }
    }

    'outer: while let Some(n) = values.next() {
        if n == 1 {
            break 'outer;
        }
    }

    // for item in values {}
    let _text = "while ready() {}";
    [1, 2].iter().for_each(|n| println!("{n}"));
    generated!();
    loop {
        if values.next().is_none() {
            break;
        }
    }
}
