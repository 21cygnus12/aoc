// Perfectly Spherical Houses in a Vacuum
use std::fs;

struct Santa {
    x: i32,
    y: i32,
}

impl Santa {
    fn new() -> Self {
        Self { x: 0, y: 0 }
    }

    fn step(
        &mut self,
        instruction: &char,
        houses_visited: &mut Vec<(i32, i32)>,
    ) {
        match instruction {
            '^' => self.y += 1,
            'v' => self.y -= 1,
            '>' => self.x += 1,
            '<' => self.x -= 1,
            _ => (),
        }

        if !houses_visited.contains(&(self.x, self.y)) {
            houses_visited.push((self.x, self.y));
        }
    }
}

fn main() {
    let input = fs::read_to_string("input").unwrap();

    let mut houses_visited: Vec<(i32, i32)> = vec![(0, 0)];

    let mut santa_1 = Santa::new();

    for instruction in input.chars() {
        santa_1.step(&instruction, &mut houses_visited);
    }

    println!("{}", houses_visited.len());

    let mut houses_visited: Vec<(i32, i32)> = vec![(0, 0)];

    let mut santa_1 = Santa::new();
    let mut santa_2 = Santa::new();

    for (i, instruction) in input.chars().enumerate() {
        if i % 2 == 0 {
            santa_1.step(&instruction, &mut houses_visited);
        } else {
            santa_2.step(&instruction, &mut houses_visited);
        }
    }

    println!("{}", houses_visited.len());
}
