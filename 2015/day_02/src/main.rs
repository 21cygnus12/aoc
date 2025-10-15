// I Was Told There Would Be No Math
use std::fs;

// 2*l*w + 2*w*h + 2*h*l
fn main() {
    let input = fs::read_to_string("input").unwrap();

    let mut total_paper = 0;
    for line in input.lines() {
        let dimensions = line.split('x').map(|num| num.parse().unwrap()).collect();
        total_paper += calculate_needed_paper(dimensions)
    }

    println!("{}", total_paper);
}

fn calculate_needed_paper(dimensions: Vec<u32>) -> u32 {
    let length = dimensions[0];
    let width = dimensions[1];
    let height = dimensions[2];

    let side_areas = vec![length * width, width * height, height * length];
    let smallest_side = *side_areas.iter().min().unwrap();

    let needed_paper = side_areas
        .iter()
        .fold(smallest_side, |amount, side| amount + 2 * side);
    needed_paper
}
