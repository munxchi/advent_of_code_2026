use std::collections::HashSet;
use std::fs;

use itertools::Itertools;

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();

    let buttons: Vec<&str> = input.split_whitespace().collect();

    let combos =
        (1..100).flat_map(|k| itertools::repeat_n(buttons.iter(), k).multi_cartesian_product());

    let mut distinct_numbers: HashSet<u32> = HashSet::new();

    for combo in combos {
        let mut display: u32 = 0;

        for button in combo {
            if button.contains('*') {
                let num = &button[2..button.len() - 1];
                display *= num.parse::<u32>().unwrap();
            } else if button.contains('/') {
                let num = &button[2..button.len() - 1];
                display /= num.parse::<u32>().unwrap();
            } else if button.contains('-') {
                let a = &button[1..2];
                let b = &button[4..button.len() - 1];
                let display_str = display.to_string();
                display = display_str.replace(a, b).parse().unwrap();
            } else if button.contains("oct") {
                display = format!("{:o}", display).parse().unwrap();
            } else if button.contains("bksp") {
                display /= 10;
            } else {
                display *= 10;
                display += &button[1..button.len() - 1].parse().unwrap();
            }
        }
        distinct_numbers.insert(display);
    }

    println!("{:?}", distinct_numbers.iter().sum::<u32>());
}
