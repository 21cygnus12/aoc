// Doesn't He Have Intern-Elves For This?
use std::fs;

fn is_nice(input: &str) -> bool {
    let vowels = "aeiou";

    let mut vowel_count = 0;

    for c in input.chars() {
        if vowels.contains(c) {
            vowel_count += 1;
        }
    }

    let mut has_pair = false;
    let mut has_bad_string = false;

    for window in input.as_bytes().windows(2) {
        if window[0] == window[1] {
            has_pair = true;
        }

        let bad_strings = ["ab", "cd", "pq", "xy"];

        if bad_strings.contains(&str::from_utf8(window).unwrap()) {
            has_bad_string = true;
        }
    }

    if vowel_count < 3 || !has_pair || has_bad_string {
        return false;
    }

    true
}

fn main() {
    let input = fs::read_to_string("input").unwrap();

    let mut num_nice = 0;

    for line in input.lines() {
        if is_nice(line) {
            num_nice += 1;
        }
    }
    println!("{}", num_nice);
}
