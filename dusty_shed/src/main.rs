use std::collections::HashMap;
use std::fs;

fn main() {
    let mut frequency: HashMap<u32, usize> = HashMap::new();

    let mut n = 0;
    for line in fs::read_to_string("input.txt").unwrap().lines() {
        *frequency.entry(line.parse().unwrap()).or_insert(0) += 1;
        n += 1;
    }

    let mut total_frequencies: Vec<Vec<u32>> = vec![vec![]; n];

    for (num, count) in frequency.iter() {
        total_frequencies[*count - 1].push(*num);
    }

    let three_most_common_product = total_frequencies
        .iter()
        .flatten()
        .copied()
        .rev()
        .take(3)
        .reduce(|a, b| a * b)
        .unwrap();

    let three_least_common_product = total_frequencies
        .iter()
        .flatten()
        .copied()
        .take(3)
        .reduce(|a, b| a * b)
        .unwrap();

    println!("{}", three_most_common_product);
    println!("{}", three_least_common_product);
}
