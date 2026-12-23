fn main() {
    /*
    let mut seed = String::from("abcde");
    let password_start = 60;
    let password_length = 8;
    */
    let mut seed = String::from("abcde");
    let password_start = 100000000000060;
    let password_length = 8;

    for n in 1.. {
        let i = n-1;
        let i_prime = i+n;

        if n % 1000 == 0 {
            println!("n={}", n);
        }
        //println!("N={} i={} i_prime={} Current seed={}", n, i, i_prime, seed);

        let addition: &str = &seed[i..i_prime];
        //println!("--- Slice {} in reverse", addition);
        let reversed: String = addition.chars().rev().collect();
        //println!("+++ Reversed {}", reversed);

        seed.push_str(&reversed);

        if seed.len() > password_start + password_length {
            break;
        }
    }

    println!("Full seed={}", seed);
    println!("Password={}", &seed[password_start-1..password_start + password_length-1]);
}