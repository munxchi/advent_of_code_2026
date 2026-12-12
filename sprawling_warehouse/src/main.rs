use std::fs;

fn main() {
    let mut acc: i64 = 2026;

    for line in fs::read_to_string("input.txt").unwrap().lines() {
        let mut equation = line;
        if line.contains("if") {
            let (statement, condition) = line.split_once("if").unwrap();

            if condition.contains('>') {
                let (_acc, val) = condition.split_once('>').unwrap();
                if !(acc > val.trim().parse().unwrap()) {
                    continue;
                }
            } else {
                let (_acc, val) = condition.split_once('<').unwrap();
                if !(acc < val.trim().parse().unwrap()) {
                    continue;
                }
            }

            equation = statement;
        }

        let (_, new_value) = equation.split_once('=').unwrap();
        if new_value.contains('+') {
            let (_acc, x) = new_value.trim().split_once('+').unwrap();
            acc += x.trim().parse::<i64>().unwrap();
        } else {
            let (x, _acc) = new_value.trim().split_once(" -").unwrap();
            acc = x.trim().parse::<i64>().unwrap() - acc;
        }
    }

    println!("{}", acc);
}
