use std::fs;

fn main() {
    let contents = fs::read_to_string("01_input.txt").unwrap();
    println!("Hello, world!");
}
