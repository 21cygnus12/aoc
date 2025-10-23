// Doesn't He Have Intern-Elves For This?
use std::collections::HashMap;
use std::fs;

fn is_nice1(input: &str) -> bool {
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

fn is_nice2(input: &str) -> bool {
    let mut has_two_pair = false;

    let mut map = HashMap::new();

    for i in 0..input.len() - 1 {
        let pair = &input[i..i + 2];

        if let Some(j) = map.get(pair) {
            if i - j >= 2 {
                has_two_pair = true;
                break;
            }
        }
        map.entry(pair).or_insert(i);
    }

    let mut has_sandwhich = false;

    for window in input.as_bytes().windows(3) {
        if window[0] == window[2] {
            has_sandwhich = true;
        }
    }

    if !has_two_pair || !has_sandwhich {
        return false;
    }
    true
}

fn main() {
    let input = fs::read_to_string("input").unwrap();

    let mut num_nice1 = 0;
    let mut num_nice2 = 0;

    for line in input.lines() {
        if is_nice1(line) {
            num_nice1 += 1;
        }

        if is_nice2(line) {
            num_nice2 += 1;
        }
    }
    println!("{}", num_nice1);
    println!("{}", num_nice2);
}
