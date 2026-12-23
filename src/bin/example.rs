use std::env;

fn main() {
    // Prints each argument on a separate line
    for argument in env::args() {
        println!("{argument}");
    }
    let test = parser();

    println!("Test {:?}", test);
}

fn parser() -> Vec<u32> {
    let input = std::fs::read_to_string("puzzle-input-example.txt").unwrap();
    
    let mut id_numbers = Vec::new();
    
    for line in input.lines() {
        id_numbers.push(line.trim().parse().unwrap());
    }

    return id_numbers
}

fn add_stuff(a: u8, b: u8) -> u8 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_example() {
        assert_eq!(add_stuff(10, 5), 13);
    }

}