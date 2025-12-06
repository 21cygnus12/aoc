use std::fs;

fn main() {
    let input = fs::read_to_string("input").unwrap();

    let mut solution = 0;

    let mut grid: Vec<Vec<bool>> = Vec::new();

    for (y, line) in input.lines().enumerate() {
        grid.push(Vec::new());
        for ch in line.chars() {
            match ch {
                '@' => grid[y].push(true),
                '.' => grid[y].push(false),
                _ => (),
            }
        }
    }

    loop {
        let mut new_solution = 0;
        let mut new_grid = grid.clone();
        for (y, row) in grid.iter().enumerate() {
            for (x, _) in row.iter().enumerate() {
                if grid[y][x] {
                    if count_adjacent(x as i32, y as i32, &grid) < 4 {
                        new_solution += 1;
                        new_grid[y][x] = false;
                    }
                }
            }
        }
        if new_solution == 0 {
            break;
        }
        grid = new_grid;
        solution += new_solution;
    }

    println!("{}", solution);
}

fn count_adjacent(x: i32, y: i32, grid: &Vec<Vec<bool>>) -> u32 {
    let adjacent_coords = [
        (-1, -1),
        (-1, 0),
        (-1, 1),
        (0, 1),
        (1, 1),
        (1, 0),
        (1, -1),
        (0, -1),
    ];

    let mut num_adjacent = 0;

    for (dx, dy) in adjacent_coords {
        if x + dx < 0 || y + dy < 0 {
            continue;
        }
        if let Some(vec) = grid.get((y + dy) as usize) {
            if let Some(cell) = vec.get((x + dx) as usize) {
                if *cell {
                    num_adjacent += 1;
                }
            }
        }
    }
    num_adjacent
}
