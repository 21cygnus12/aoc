// Probably a Fire Hazard
use std::fs;

fn main() {
    let input = fs::read_to_string("input").unwrap();

    let mut grid1 = vec![vec![false; 1000]; 1000];
    let mut grid2 = vec![vec![0; 1000]; 1000];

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
                        grid1[y][x] = true;
                        grid2[y][x] += 1;
                    }
                    "off" => {
                        grid1[y][x] = false;
                        if grid2[y][x] > 0 {
                            grid2[y][x] -= 1;
                        }
                    }
                    "toggle" => {
                        if grid1[y][x] {
                            grid1[y][x] = false;
                        } else {
                            grid1[y][x] = true;
                        }
                        grid2[y][x] += 2;
                    }
                    _ => (),
                }
            }
        }
    }
    let mut total_lit = 0;

    for row in grid1 {
        for light in row {
            if light {
                total_lit += 1;
            }
        }
    }
    let mut total_brightness = 0;

    for row in grid2 {
        for light in row {
            total_brightness += light;
        }
    }
    println!("{}", total_lit);
    println!("{}", total_brightness);
}
