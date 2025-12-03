use std::fs;

fn main() {
    let input = fs::read_to_string("input").unwrap();

    let mut solution = 0;
    for range in input.trim().split(",") {
        let parts: Vec<&str> = range.split("-").collect();

        let start: u64 = parts[0].parse().unwrap();
        let end: u64 = parts[1].parse().unwrap();

        for i in start..=end {
            let num = i.to_string();

            let halves = num.split_at(num.len() / 2);

            if halves.0 == halves.1 {
                solution += i;
            }
        }
    }

    println!("{}", solution);
}
