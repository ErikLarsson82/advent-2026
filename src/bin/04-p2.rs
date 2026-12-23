use Color::*;

fn main() {
    //assert_eq!(solve("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"), 16);

    let mut input = String::new();
    for line in parser("puzzle-inputs/04.txt").trim().lines().into_iter() {
        input.push_str(line.trim());
    }
    println!("Input: {}", input);
    println!("Solution: {}", solve(&input));
}

#[derive(Debug, Clone, PartialEq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Illegible
}


impl Color {
    fn from_char(c: char) -> Self {
        match c {
            'r' => Red,
            'o' => Orange,
            'y' => Yellow,
            'g' => Green,
            'b' => Blue,
            'v' => Violet,
            '?' => Illegible,
            _ => panic!("No equivalent enum variant found")
        }
    }
}

fn parser(path: &str) -> String {
    std::fs::read_to_string(path).unwrap().trim().to_string()
}

fn validate(barcode: &Vec<Color>, instruction_set: Vec<Color>) -> bool {
    let cyclic_instruction_set: Vec<Color> = instruction_set.clone().into_iter().cycle().take(barcode.len()).collect();
    //println!("");
    //println!("Validation");
    //println!("After expanding non cyclic {:?} to length {} its now this: {:?}", instruction_set, barcode.len(), cyclic_instruction_set);

    for (index, barcode) in barcode.iter().enumerate() {
        if *barcode == Illegible {
            continue;
        }
        if cyclic_instruction_set[index] == Illegible {
            continue;
        }
        if *barcode != cyclic_instruction_set[index] {
            //println!("invalidation event found at index {}     {:?} != {:?}", index, *barcode, cyclic_instruction_set[index]);
            return false
        }
        //println!("match {:?} {:?} (cyclic_instruction_set(index={:?}))", barcode, cyclic_instruction_set[index], index);
    }

    true
}

fn solve(barcode_str: &str) -> u16 {
    let barcode: Vec<Color> = barcode_str.chars().into_iter().map(Color::from_char).collect();
    
    for i in 1..10000 {
        let attempt: Vec<Color> = barcode.clone().into_iter().take(i).collect();
        let valid = validate(&barcode, attempt.clone());
        if valid {
            println!("Found solution and length: {}", i);
            return i as u16
        } else {
            //println!("Invalid attempt {}", attempt.len());
        }
    }

    panic!("Gief fore CPU plz");
}