// The Ideal Stocking Stuffer
fn main() {
    let key = "iwrupvqb";

    let mut min5 = 0;

    loop {
        let input = format!("{}{}", key, min5);

        let output = format!("{:x}", md5::compute(input));

        if output.chars().take(5).all(|c| c == '0') {
            break;
        }

        min5 += 1;
    }

    println!("{}", min5);
}
