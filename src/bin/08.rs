fn main() {
    /*
    let mut seed = String::from("abcde");
    let password_start = 60;
    let password_length = 8;
    */
    let mut seed = String::from("bvkfpthd");
    let password_start = 1392;
    let password_length = 16;

    println!("seed[0..1] {}", &seed[0..1]);
    println!("seed[0..2] {}", &seed[0..2]);
    println!("seed[0..3] {}", &seed[0..3]);
    println!("seed[1..1] {}", &seed[1..1]);
    println!("seed[1..2] {}", &seed[1..2]);
    println!("seed[1..3] {}", &seed[1..3]);
    println!("seed[2..5] {}", &seed[2..5]);

    for n in 1.. {
        let i = n-1;
        let i_prime = i+n;
        println!("N={} i={} i_prime={} Current seed={}", n, i, i_prime, seed);

        let addition: &str = &seed[i..i_prime];
        println!("--- Slice {} in reverse", addition);
        let reversed: String = addition.chars().rev().collect();
        println!("+++ Reversed {}", reversed);

        seed.push_str(&reversed);

        if seed.len() > password_start + password_length {
            break;
        }
    }

    println!("Full seed={}", seed);
    println!("Password={}", &seed[password_start-1..password_start + password_length-1]);
}