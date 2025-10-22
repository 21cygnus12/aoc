// I Was Told There Would Be No Math
use std::fs;

// 2*l*w + 2*w*h + 2*h*l
fn main() {
    let input = fs::read_to_string("input").unwrap();

    let mut total_feet = 0;
    let mut total_ribbon = 0;

    for line in input.lines() {
        let mut dimensions: Vec<u32> =
            line.split("x").map(|i| i.parse().unwrap()).collect();
        dimensions.sort();

        let l = dimensions[0];
        let w = dimensions[1];
        let h = dimensions[2];

        let smallest_side_area = l * w;
        let surface_area = 2 * l * w + 2 * w * h + 2 * h * l;

        total_feet += surface_area + smallest_side_area;

        let smallest_perimeter = 2 * l + 2 * w;
        let volume = l * w * h;

        total_ribbon += smallest_perimeter + volume;
    }

    println!("{}", total_feet);
    println!("{}", total_ribbon);
}
