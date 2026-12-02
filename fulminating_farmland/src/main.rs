use enum_rotate::EnumRotate;
use std::fs;

#[derive(EnumRotate, PartialEq, Debug)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

fn main() {
    let program = fs::read_to_string("input.txt").unwrap();

    let total_distance: u32 = distance(program.trim());
    println!("Program distance: {total_distance}");

    let rearranged_program: String = ['r', 'v', 'b', 'g', 'y', 'o']
        .iter()
        .map(|&p| {
            let count = program.bytes().filter(|&b| b == p as u8).count();
            std::iter::repeat_n(p, count).collect::<String>()
        })
        .collect();

    let new_distance = distance(&rearranged_program);
    println!("Rearranged program distance: {new_distance}");
}

fn char_to_color(c: char) -> Color {
    use crate::Color::*;
    match c {
        'r' => Red,
        'o' => Orange,
        'y' => Yellow,
        'g' => Green,
        'b' => Blue,
        'v' => Violet,
        _ => panic!("char should be one of r, o, y, g, b, v"),
    }
}

fn distance(program: &str) -> u32 {
    let mut current_position = Color::Red;
    program
        .chars()
        .map(|waypoint| {
            let next_position = char_to_color(waypoint);
            if next_position == current_position {
                6
            } else {
                let mut distance = 0;
                while current_position != next_position {
                    distance += 1;
                    current_position.rotate_next();
                }
                distance
            }
        })
        .sum()
}
