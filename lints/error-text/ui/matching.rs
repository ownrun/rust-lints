use std::error::Error;
use std::fmt;
use std::io;

#[derive(Debug)]
struct Coded(u16);

impl fmt::Display for Coded {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "code {}", self.0)
    }
}

impl Error for Coded {}

fn rejected(err: &io::Error, boxed: Box<dyn Error>, coded: Coded) -> bool {
    let text = err.to_string();
    let lower = format!("{boxed:#}").to_lowercase();
    let kind = match coded.to_string().as_str() {
        "code 1" => 1,
        _ => 2,
    };
    err.to_string().contains("denied")
        || text.starts_with("permission")
        || lower.contains("timed out")
        || format!("failed: {}", coded).ends_with("404")
        || coded.to_string() == "code 5"
        || "code 6" != &*coded.to_string()
        || kind == 1
}

fn patterns(err: &io::Error) -> bool {
    if let "denied" = err.to_string().as_str() {
        return true;
    }
    matches!(err.to_string().trim_start(), "denied" | "refused")
}

fn generic<E: Error>(err: E) -> bool {
    err.to_string().contains("denied")
}

fn accepted(err: &io::Error, coded: Coded, input: &str) -> bool {
    let shown = err.to_string();
    println!("{shown}");
    let label = format!("{}", coded.0);
    err.kind() == io::ErrorKind::PermissionDenied
        || coded.0 == 404
        || label.contains("4")
        || input.to_string().contains("error")
        || format!("{input}").contains("error")
        || shown.is_empty()
        || shown != coded.to_string()
}

fn display(err: &io::Error, source: &io::Error, name: &str) -> String {
    let mut reused = err.to_string();
    println!("{reused}");
    reused = name.to_string();
    if reused.contains("a") || err.to_string().contains(&source.to_string()) {
        return reused;
    }
    let text = err.to_string();
    match text.strip_prefix("error: ") {
        Some(rest) => rest.to_string(),
        None => match err.to_string() {
            shown => shown,
        },
    }
}

fn main() {}
