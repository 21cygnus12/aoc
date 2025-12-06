use std::fs;

fn main() {
    let input = fs::read_to_string("input").unwrap();

    let mut solution: u64 = 0;

    let mut rows = Vec::new();

    for line in input.lines().take(4) {
        let parts: Vec<u64> = line
            .split_whitespace()
            .map(|part| part.parse().unwrap())
            .collect();
        rows.push(parts);
    }

    let operations: Vec<&str> = input.lines().last().unwrap().split_whitespace().collect();

    for (i, operation) in operations.iter().enumerate() {
        let mut column = Vec::new();
        for row in rows.iter() {
            column.push(row[i]);
        }

        match operation.as_ref() {
            "+" => solution += column.iter().sum::<u64>(),
            "*" => solution += column.iter().product::<u64>(),
            _ => (),
        }
    }

    println!("{}", solution);
}
