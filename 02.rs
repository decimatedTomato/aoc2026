use std::collections::HashMap;
use std::fs;

fn main() {
    let contents = fs::read_to_string("02_input.txt").unwrap();
    let contents = contents.trim();
    let indices = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]); 
    let mut travelled = 0;
    let mut current_color = 'r';
    for color in contents.chars() {
        travelled += (indices.len() + indices[&color] - indices[&current_color]) % indices.len();
        if current_color == color { travelled += 6; }
        current_color = color;
    }
    println!("{}", travelled); 
}
