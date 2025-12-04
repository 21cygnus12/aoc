use std::fs;

fn main() {
    let input = fs::read_to_string("input").unwrap();

    let mut solution = 0;

    for bank in input.lines() {
        solution += find_max(bank);
    }

    println!("{}", solution);
}

fn find_max(bank: &str) -> u32 {
    let (mut max, mut max_index) = (0, 0);
    for (i, battery) in bank[..bank.len() - 1]
        .chars()
        .map(|c| c.to_digit(10).unwrap())
        .enumerate()
    {
        if battery * 10 > max {
            max = battery * 10;
            max_index = i;
        }
    }

    max += bank
        .chars()
        .skip(max_index + 1)
        .map(|c| c.to_digit(10).unwrap())
        .max()
        .unwrap();
    max
}
