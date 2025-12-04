use std::fs;

fn main() {
    let input = fs::read_to_string("input").unwrap();

    let mut solution = 0;

    for bank in input.lines() {
        solution += find_max(bank);
    }

    println!("{}", solution);
}

fn find_max(bank: &str) -> u64 {
    let mut max = 0;
    let mut max_battery = 0;
    let mut max_index = 0;
    for power in (0..12).rev() {
        let mut max_digit = 0;
        for (i, battery) in bank[max_battery..bank.len() - power]
            .chars()
            .map(|c| c.to_digit(10).unwrap() as u64)
            .enumerate()
        {
            if battery > max_digit {
                max_digit = battery;
                max_index = i;
            }
        }
        max_battery += max_index + 1;
        max += max_digit * 10_u64.pow(power as u32);
    }
    max
}
