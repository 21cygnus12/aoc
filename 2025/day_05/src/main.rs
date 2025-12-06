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

    ranges.sort();

    let mut non_overlapping = Vec::new();

    let mut range = ranges[0];

    for curr_range in ranges.iter().skip(1) {
        if curr_range.0 <= range.1 {
            range.1 = range.1.max(curr_range.1);
        } else {
            non_overlapping.push(range);
            range = *curr_range;
        }
    }
    non_overlapping.push(range);

    for non_overlapping_range in non_overlapping {
        solution += non_overlapping_range.1 - non_overlapping_range.0 + 1;
    }

    println!("{}", solution);
}
