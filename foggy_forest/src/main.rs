use std::fs;

fn main() {
    let grid: Vec<Vec<char>> = fs::read_to_string("input.txt")
        .unwrap()
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let mut total_squares = 0;

    for row in 0..grid.len() - 1 {
        for col in 0..grid[0].len() - 1 {
            if grid[row][col] == '.' {
                continue;
            }

            let count = grid.len() - row.max(col);
            for i in 1..count {
                if grid[row + i][col] == '#'
                    && grid[row][col + i] == '#'
                    && grid[row + i][col + i] == '#'
                {
                    total_squares += 1;
                }
            }
        }
    }

    println!("{}", total_squares);
}
