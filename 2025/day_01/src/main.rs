use std::fs;

enum SpinDirection {
    Left,
    Right,
}

fn main() {
    let input = fs::read_to_string("input").unwrap();

    let mut pointing_at = 50;

    let mut solution = 0;
    for line in input.lines() {
        let (direction, amount) = line.split_at(1);
        let amount: i32 = amount.parse().unwrap();

        let spin_direction = match direction {
            "L" => SpinDirection::Left,
            "R" => SpinDirection::Right,
            _ => panic!(),
        };

        pointing_at = rotate(pointing_at, amount, spin_direction);

        if pointing_at == 0 {
            solution += 1;
        }
    }

    println!("{}", solution);
}

fn rotate(start: i32, amount: i32, direction: SpinDirection) -> i32 {
    match direction {
        SpinDirection::Left => (start - amount) % 100,
        SpinDirection::Right => (start + amount) % 100,
    }
}
