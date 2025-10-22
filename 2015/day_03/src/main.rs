// Perfectly Spherical Houses in a Vacuum
use std::fs;

fn main() {
    let input = fs::read_to_string("input").unwrap();

    let mut x = 0;
    let mut y = 0;
    let mut houses_visited: Vec<(i32, i32)> = vec![(0, 0)];

    for instruction in input.chars() {
        match instruction {
            '^' => y += 1,
            'v' => y -= 1,
            '>' => x += 1,
            '<' => x -= 1,
            _ => (),
        }

        if !houses_visited.contains(&(x, y)) {
            houses_visited.push((x, y));
        }
    }

    println!("{}", houses_visited.len());
}
