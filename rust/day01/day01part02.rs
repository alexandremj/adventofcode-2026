use std::fs::read_to_string;
use std::iter::FromIterator;
use std::collections::HashMap;

fn main() {
    println!("Hello, world");

    let mut counts = HashMap::new();

    let binding = read_to_string("input").unwrap();
    for line in binding.lines() {
        if counts.contains_key(line) {
            counts.entry(line).and_modify(|counter| *counter += 1);
        } else {
            counts.insert(line, 1);
        }
    }

    let mut result = Vec::from_iter(counts.iter());
    result.sort_by(|a, b| a.1.cmp(b.1));

    println!("{} {}", result[0].0, result[0].1);
    println!("{} {}", result[1].0, result[1].1);
    println!("{} {}", result[2].0, result[2].1);

}
