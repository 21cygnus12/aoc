// Probably a Fire Hazard
use std::fs;

fn main() {
    let input = fs::read_to_string("input").unwrap();

    let mut grid = [[false; 1000]; 1000];

    for line in input.lines() {
        let mut parts: Vec<&str> = line.split_whitespace().collect();

        if parts[0] == "turn" {
            parts.remove(0);
        }

        parts.remove(2);

        let start_nums: Vec<&str> = parts[1].split(',').collect();
        let end_nums: Vec<&str> = parts[2].split(',').collect();

        let start_x: usize = start_nums[0].parse().unwrap();
        let start_y: usize = start_nums[1].parse().unwrap();
        let end_x: usize = end_nums[0].parse().unwrap();
        let end_y: usize = end_nums[1].parse().unwrap();

        for y in start_y..end_y + 1 {
            for x in start_x..end_x + 1 {
                match parts[0] {
                    "on" => {
                        grid[y][x] = true;
                    }
                    "off" => {
                        grid[y][x] = false;
                    }
                    "toggle" => {
                        if grid[y][x] {
                            grid[y][x] = false;
                        } else {
                            grid[y][x] = true;
                        }
                    }
                    _ => (),
                }
            }
        }
    }

    let mut total_lit = 0;

    for row in grid {
        for light in row {
            if light {
                total_lit += 1;
            }
        }
    }
    println!("{}", total_lit);
}
