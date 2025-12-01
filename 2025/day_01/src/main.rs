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

        pointing_at = rotate(pointing_at, amount, spin_direction, &mut solution);
    }

    println!("{}", solution);
}

fn rotate(start: i32, amount: i32, direction: SpinDirection, solution: &mut u32) -> i32 {
    let mut pointing_at = start;
    match direction {
        SpinDirection::Left => {
            for _ in 0..amount {
                pointing_at -= 1;

                if pointing_at < 0 {
                    pointing_at = 99;
                }

                if pointing_at == 0 {
                    *solution += 1;
                }
            }
            pointing_at
        }
        SpinDirection::Right => {
            for _ in 0..amount {
                pointing_at += 1;

                if pointing_at > 99 {
                    pointing_at = 0;
                }

                if pointing_at == 0 {
                    *solution += 1;
                }
            }
            pointing_at
        }
    }
}
