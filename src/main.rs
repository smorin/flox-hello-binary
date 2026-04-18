use std::env;

fn main() {
    let name = env::var("FLOX_EXTENSION_NAME").unwrap_or_else(|_| "hello-binary".to_string());
    let version = env::var("FLOX_EXTENSION_VERSION").unwrap_or_else(|_| "-".to_string());
    println!("Hello from {name} {version}");

    let args: Vec<String> = env::args().skip(1).collect();
    if !args.is_empty() {
        println!("args: {}", args.join(" "));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn smoke() {
        assert_eq!(2 + 2, 4);
    }
}
