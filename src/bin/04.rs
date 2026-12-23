use BarcodeChar::*;

fn main() {
    let mut sum: u16 = 0;
    for line in parser("puzzle-inputs/04.txt").as_str().lines() {
        let score = breadth_first_recursion_builder(line).unwrap();
        sum = sum + score as u16;
        println!("Calculating minimum instruction set for line {}    result={}", line, score);
    }
    println!("Total sum: {}", sum);
}

fn parser(path: &str) -> String {
    std::fs::read_to_string(path).unwrap().trim().to_string()
}

#[derive(Debug, Clone, PartialEq)]
enum BarcodeChar {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Wildcard
}

static _BARCODE_ARRAY: [BarcodeChar; 7] = [Red, Orange, Yellow, Green, Blue, Violet, Wildcard]; 
static _ALL_INSTRUCTIONS_STR: [&str; 6] = ["r", "o", "y", "g", "b", "v"]; 

impl BarcodeChar {
    fn from_char(c: char) -> Self {
        match c {
            'r' => Red,
            'o' => Orange,
            'y' => Yellow,
            'g' => Green,
            'b' => Blue,
            'v' => Violet,
            '?' => Wildcard,
            _ => panic!("No equivalent enum variant found")
        }
    }
    fn from_index(i: u8) -> Self {
        match i {
            0 => Red,
            1 => Orange,
            2 => Yellow,
            3 => Green,
            4 => Blue,
            5 => Violet,
            6 => panic!("Illogical to generate wildcard"),
            _ => panic!("No equivalent enum variant found")
        }
    }
}

fn _barcode_string_slice_from_index(i: u8) -> &'static str {
    _ALL_INSTRUCTIONS_STR[i as usize]
}

fn breadth_first_recursion_builder(input_barcode: &str) -> Option<u8> {
    let mut instruction_round: Vec<Vec<u8>> = vec![];

    // bootstrap
    for instruction in 0..6 {
        instruction_round.push(vec![instruction]);
    }
    //println!("After bootstrap {:?}", instruction_round);

    let mut iteration = 0;
    loop {
        iteration = iteration + 1;

        for instruction_set in instruction_round.clone() {
            if validate(input_barcode, barcode_str_from_fixed_size_number_set(input_barcode.len() as u8, instruction_set)) {
                return Some(iteration)
            }
        }

        let mut additions: Vec<Vec<u8>> = vec![];

        for previous_round in instruction_round.clone().into_iter() {
            for instruction in 0..6 {
                let mut new_addition = previous_round.to_vec();
                new_addition.push(instruction as u8);
                additions.push(new_addition);
            }
        }
        instruction_round = additions.clone();

        //println!("additions (len={})", additions.len());

        if iteration > 7 {
            return None;
        }
    }
}

fn barcode_str_from_fixed_size_number_set(size: u8, input_vec: Vec<u8>) -> Vec<BarcodeChar> {
    let mut barcode_vector: Vec<BarcodeChar> = vec![];

    for index in input_vec.iter() {
        barcode_vector.push(BarcodeChar::from_index(*index));
    }

    barcode_vector.clone().into_iter().cycle().take(size as usize).collect()
}


fn _recursion_builder(input_vec: Vec<u8>) {
    println!("Im being called with {:?}", input_vec);
    if input_vec.len() > 2 {
        return
    }

    let mut new_vec = input_vec.to_vec();
    new_vec.push(5);
    _recursion_builder(new_vec);

    let mut new_vec2 = input_vec.to_vec();
    new_vec2.push(7);
    _recursion_builder(new_vec2);
    //let new_vec2 = new_vec.to_vec().push(1337);
    //println!("new_vec2 {:?}", new_vec2);
    //let extension: Vec<u8> = vec![0];
    //let mut my_clone = input_vec.clone();
    //let more: Vec<u8> = my_clone.extend([1,2,3]);
    //recursion_builder();
}

fn _find_shortest_instruction_set(_barcode_str: &str) -> u8 {
    8
    /*
    let mut instruction_round: Vec<&str> = vec![];

    let mut iteration = 0;
    loop {        
        println!("iteration {}", iteration);

        // ta hela instruction round och ersätt med en ny vec som har alla nya möjligheter (denna växer exponentiellt löl)

        if instruction_round.len() == 0 {
            // Bootstrap
            for instruction in ALL_INSTRUCTIONS_STR.iter() {
                instruction_round.push(*instruction);
            }
            println!("After bootstrap {:?}", instruction_round);
        } else {
            // dis gonna be good
            let mut additions: Vec<String> = vec![];
            for item in &instruction_round[..] {
                for instruction in ALL_INSTRUCTIONS_STR.iter() {
                    let new_konkelberry = String::from(*item) + instruction;
                    instruction_round.push(new_konkelberry.as_str());
                }
            }
            instruction_round.concat(additions.iter().map(|x|x.as_str()));
            //let my_clone = additions.clone();
            //instruction_round = my_clone.iter().map(|s| s.as_str()).collect();
        }

        iteration = iteration + 1;

        if iteration > 2 {
            panic!("Prematurt");
        }
    }*/
    
    
    //return find_shortest_instruction_set_subroutine(barcode_str, String::from("").as_str());
    
}

fn _find_shortest_instruction_set_subroutine(barcode_str: &str, instruction_str: &str) -> u8 {
    if instruction_str.len() > 3 {
        panic!("Noo");
    }
    for instruction in _ALL_INSTRUCTIONS_STR.iter() {
        //if validate(barcode_str, instruction) {
        if false {
            println!("I found valid {}", instruction);
            return instruction_str.len() as u8 + 1;
        } else {
            println!("I found invalid {}", instruction);
            let new_iteration: String = instruction_str.to_owned();
            let concated = new_iteration + instruction;
            return _find_shortest_instruction_set_subroutine(barcode_str, &concated);
        }
    }
    panic!("Should not happen");
}

fn validate(barcode_str: &str, instruction_set: Vec<BarcodeChar>) -> bool {
    let barcode_list: Vec<BarcodeChar> = barcode_str.chars().into_iter().map(BarcodeChar::from_char).collect();
    
    //let instruction_set: Vec<BarcodeChar> = instruction_set_str.chars().into_iter().map(BarcodeChar::from_char).cycle().take(barcode_list.len()).collect();
    
    for (index, barcode) in barcode_list.iter().enumerate() {
        if *barcode == Wildcard {
            continue;
        }
        if *barcode != instruction_set[index] {
            //println!("At index {}     A {:?} is not equal to B {:?}", index, *barcode, instruction_set[index]);
            return false
        }
        //println!("I will match {:?} against endless_instruction_set({:?}) = {:?}", barcode, index, instruction_set[index]);
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(breadth_first_recursion_builder("??b?????").unwrap(), 1);
        assert_eq!(breadth_first_recursion_builder("rgbrgbrgbr").unwrap(), 3);
        assert_eq!(breadth_first_recursion_builder("o??v???y").unwrap(), 5);
        assert_eq!(breadth_first_recursion_builder("??bg?v??").unwrap(), 4);
        assert_eq!(breadth_first_recursion_builder("??b?????").unwrap(), 1);
        assert_eq!(breadth_first_recursion_builder("???").unwrap(), 1);
    }

    #[test]
    fn validation() {
        /*
        assert_eq!(validate("rgbrgbrgbr", "rgb"), true);
        assert_eq!(validate("rgbrgbrgbr", "rg"), false);
        assert_eq!(validate("rgbrgbrgbr", "r"), false);

        assert_eq!(validate("?rv", "vr"), true);
        assert_eq!(validate("?rv", "vrv"), true); // but longer than necessary
        assert_eq!(validate("?rv", "br"), false);

        assert_eq!(validate("o??v???y", "ovyvo"), true);
        assert_eq!(validate("o??v???y", "ovyv"), false);
        assert_eq!(validate("o??v???y", "vovyv"), false);
        assert_eq!(validate("o??v???y", "oovv"), false);

        assert_eq!(validate("??b?????", "b"), true);

        assert_eq!(validate("???", "r"), true);
        */
    }
}
