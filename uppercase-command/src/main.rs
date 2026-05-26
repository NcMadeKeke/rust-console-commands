use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.len() == 0 {
        println!("Usage: cargo run <text>");
        return;
    }

    let text = args.join(" ");
    println!("{}", text.to_uppercase());
} 