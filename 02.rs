use std::collections::HashMap;
use std::fs;
use std::iter::{once};

fn impl1(contents: &str, indices: &HashMap<char, usize>) {
    let mut travelled = 0;
    let mut current_color = 'r';
    for color in contents.chars() {
        let color_count = indices.len();
        travelled += (color_count + indices[&color] - indices[&current_color]) % color_count;
        if current_color == color {
            travelled += color_count;
        }
        current_color = color;
    }
    println!("{}", travelled);
}

fn impl2(contents: &str, indices: &HashMap<char, usize>) {
    let mut travelled = 0;
    let mut current_color = 'r';
    for color in contents.chars() {
        let color_count = indices.len() as i32;
        travelled += (color_count - 1 + indices[&color] as i32 - indices[&current_color] as i32)
            % color_count
            + 1;
        current_color = color;
    }
    println!("{}", travelled);
}

fn impl3(contents: &str, indices: &HashMap<char, usize>) {
    let color_count = indices.len() as i32;
    let res = once('r')
        .chain(contents.chars())
        .zip(contents.chars())
        .map(|(c1, c2)| {
            (color_count - 1 + indices[&c1] as i32 - indices[&c2] as i32) % color_count + 1
        })
        .sum::<i32>();
    println!("{:?}", res);
}

fn main() {
    let contents = fs::read_to_string("02_example.txt").unwrap();
    let contents = contents.trim();
    let indices = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    impl1(contents, &indices);
    impl2(contents, &indices);
    impl3(contents, &indices);
}
