// The Ideal Stocking Stuffer
fn find_hash(input: &str, target_amount: usize) -> bool {
    let output = format!("{:x}", md5::compute(input));

    output.chars().take(target_amount).all(|c| c == '0')
}

fn main() {
    let key = "iwrupvqb";

    let mut min = 0;

    loop {
        let input = format!("{}{}", key, min);

        if find_hash(&input, 5) {
            break;
        }

        min += 1;
    }
    println!("{}", min);

    loop {
        let input = format!("{}{}", key, min);

        if find_hash(&input, 6) {
            break;
        }

        min += 1;
    }
    println!("{}", min);
}
