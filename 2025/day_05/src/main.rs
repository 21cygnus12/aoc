use std::fs;

fn main() {
    let input = fs::read_to_string("input").unwrap();

    let mut solution = 0;

    let mut ranges = Vec::new();

    for line in input.lines().take_while(|line| line != &"") {
        let parts: Vec<u64> = line.split("-").map(|part| part.parse().unwrap()).collect();
        let range = (parts[0], parts[1]);
        ranges.push(range);
    }

    for line in input.lines().skip_while(|line| line != &"").skip(1) {
        let id: u64 = line.parse().unwrap();

        for range in ranges.iter() {
            if id > range.0 && id < range.1 {
                solution += 1;
                break;
            }
        }
    }

    println!("{}", solution);
}
