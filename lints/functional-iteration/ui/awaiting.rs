async fn next() -> Option<u8> {
    None
}

async fn all() -> [u8; 3] {
    [1, 2, 3]
}

async fn allowed() {
    for _ in 0..3 {
        next().await;
    }
    while let Some(_) = next().await {}
    while next().await.is_some() {}
    for _ in 0..3 {
        while next().await.is_some() {}
    }
}

async fn rejected() {
    // The header awaits once, before the first iteration.
    for _ in all().await {}
    for _ in 0..3 {
        drop(async { next().await });
        let _closure = async || next().await;
        async fn inner() {
            next().await;
        }
        drop(inner());
    }
    for _ in 0..3 {
        next().await;
        for _ in 0..3 {}
    }
}

fn main() {
    drop(allowed());
    drop(rejected());
}
