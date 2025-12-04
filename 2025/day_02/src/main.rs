use std::fs;

fn main() {
    let input = fs::read_to_string("input").unwrap();

    let mut solution = 0;
    for range in input.trim().split(",") {
        let parts: Vec<&str> = range.split("-").collect();

        let start: u64 = parts[0].parse().unwrap();
        let end: u64 = parts[1].parse().unwrap();

        for i in start..=end {
            let num_str = i.to_string();
            let slice: Vec<char> = num_str.chars().collect();

            for j in 1..num_str.len() {
                let first = slice.chunks(j).next().unwrap();

                if slice.chunks(j).all(|chunk| chunk == first) {
                    solution += i;
                    break;
                }
            }
        }
    }

    println!("{}", solution);
}
