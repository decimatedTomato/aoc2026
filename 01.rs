use std::fs;
use std::collections::HashMap;

fn main() {
    let contents = fs::read_to_string("01_input.txt").unwrap();
    let lines = contents.trim().split("\n");
    let mut frequencies = HashMap::new();
    for line in lines {
        let count = frequencies.entry(line).or_insert(0);
        *count += 1;
    }
    let mut highest_frequencies = frequencies.iter()
        .collect::<Vec<_>>();
    highest_frequencies.sort_by(|a, b| b.1.cmp(&a.1));
    let res = highest_frequencies
        .into_iter()
        .take(3)
        .map(|e| e.0.parse::<i32>().unwrap())
        .reduce(|acc, x| acc * x).unwrap();
    println!("{:?}", res);
}
