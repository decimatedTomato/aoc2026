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
    let mut lowest_frequencies = frequencies.iter()
        .collect::<Vec<_>>();
    lowest_frequencies.sort_by(|a, b| a.1.cmp(&b.1));
    let res = lowest_frequencies
        .into_iter()
        .take(3)
        .map(|e| e.0.parse::<i32>().unwrap())
        .reduce(|acc, x| acc * x).unwrap();
    println!("{:?}", res);
}
