// Not Quite Lisp
use std::fs;

fn main() {
    let input = fs::read_to_string("input").unwrap();

    let mut floor = 0;
    let mut first_basement_entry_index: Option<usize> = None;
    for (i, c) in input.chars().enumerate() {
        match c {
            '(' => floor += 1,
            ')' => floor -= 1,
            _ => unreachable!(),
        }

        if first_basement_entry_index.is_none() && floor < 0 {
            first_basement_entry_index = Some(i + 1);
        }
    }

    println!("{}", floor);
    println!("{}", first_basement_entry_index.unwrap());
}
