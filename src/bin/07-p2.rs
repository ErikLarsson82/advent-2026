use std::collections::HashMap;


fn main() {
    let raw_str = parser("puzzle-inputs/07.txt");
    let instruction_set: HashMap<Id, Instruction> = parse_lines(&raw_str);
    //let mut values: HashMap<&str, Position> = HashMap::new();

    //dig_on(instruction_set.get("X").expect("This should be here"));
    //dig_on(instruction_set.get("FNCMND").expect("This should be here"));

    //dig_on(Id("QKQT"), &instruction_set); // This should terminate in an endless loop after some iterations

    // DJ needs both QKQT and BVGNTT but QKQT should terminate in an endless loop
    dig_on(Id("DJ"), &instruction_set);

    // There is 3 MNBGW
    // MNBGW is +212,+34 from HK
    // MNBGW is between SPVQC and TSBRPG
    // MNBGW is +6,-55 from FNCMND

    // GGKT is between JSRPMS and SMT - det går att räkna ut den tredje givet 2 andra oavsett vilka
    // GGKT is -71,+208 from KPCHSW
    // GGKT is -71,+208 from QCFGJ
}

fn dig_on(id: Id, instruction_set: &HashMap<Id, Instruction>) {
    let mut visited: Vec<Id> = vec![];
    dig_on_subroutine(id, instruction_set, &mut visited);
}

fn dig_on_subroutine<'a>(input_id: Id<'a>, instruction_set: &HashMap<Id<'a>, Instruction<'a>>, visited: &mut Vec<Id<'a>>) -> CalculationResult {
    println!("Digging for {:?}", input_id);
    if visited.contains(&input_id) {
        println!("Ive visited this before, loop detection activated");
        return CalculationResult::EndlessLoop;
    }
    visited.push(input_id);
    // Use the location as a key and see if we have an instruction
    if let Some(instruction) = instruction_set.get(&input_id) {
        match instruction {
            Instruction::Location(pos) => {
                println!("Im done and will return this pos={:?}, no more recursion", pos);
                panic!("Done");
            },
            Instruction::Between(id, _) => {
                println!("Between: I need to know id={:?} first", id);
                
                let result = dig_on_subroutine(*id, instruction_set, visited);
                match result {
                    CalculationResult::EndlessLoop => return CalculationResult::EndlessLoop,
                    CalculationResult::Success(pos) => {
                        return CalculationResult::Success(Position { x: pos.x + 1, y: 1337 })   
                    }
                }
            },
            Instruction::RelativeTo(pos, id_prime) => {
                println!("RelativeTo: I need to know id={:?} first", id_prime);
                let result = dig_on_subroutine(*id_prime, instruction_set, visited);
                println!("I will compare pos={:?} with result={:?}", pos, result);
                match result {
                    CalculationResult::EndlessLoop => return CalculationResult::EndlessLoop,
                    CalculationResult::Success(pos) => {
                        return CalculationResult::Success(Position { x: pos.x + 1, y: 1337 })   
                    }
                }
            }
        }
    }

    // Hhmm it wasnt there, but lets iterate through all other instructions to see if its hiding there
    for (key, instruction) in instruction_set {
        match instruction {
            Instruction::Location(pos) => {
                // println!("I should not find something here");
            },
            Instruction::Between(id, id_prime) => {
                if input_id == *id || input_id == *id_prime {
                    println!("I found it in the long list, its one of these key={:?} id={:?} id_prime={:?}", key, id, id_prime);
                    panic!("Done");
                }
            },
            Instruction::RelativeTo(pos, id) => {
                if input_id == *id {
                    println!("I found it in the long list, its id={:?}", key);
                    let result = dig_on_subroutine(*key, instruction_set, visited);
                    match result {
                        CalculationResult::EndlessLoop => return CalculationResult::EndlessLoop,
                        CalculationResult::Success(pos) => {
                            return CalculationResult::Success(Position { x: pos.x + 1, y: 1337 })   
                        }
                    }
                    //return CalculationResult::Success(Position { x: 1337, y: 1337 })
                }
                //let result = dig_on(id.0, instruction_set);
                //println!("I will compare pos={:?} with result={:?}", pos, result);            
            }
        }
    }
    panic!("This should not happen");
}

fn is_eligble(instruction: &Instruction, values: &HashMap<&str, Position>) -> bool {
    match instruction {
        Instruction::Location(_) => true,
        Instruction::Between(id, id_prime) => {
            //let amount = vec![];
            //if values.contains_key(instruction)
            //println!("match on {} {}", &id.0, &id_prime.0);
            // DONT CHECK IF I HAVE INSTRUCTION, CHECK IF I HAVE VALUE!
            return values.contains_key(&id.0) && values.contains_key(&id_prime.0)
        },
        Instruction::RelativeTo(_, id) => {
            //println!("match on {}", &id.0);
            return values.contains_key(&id.0)
        }
    }
}

fn between(pos_a: &Position, pos_b: &Position) -> Position {
    let x = {
        if pos_a.x > pos_b.x {
            let diff = pos_a.x - pos_b.x;
            pos_a.x - (diff / 2)
        } else {
            let diff = pos_b.x - pos_a.x;
            pos_b.x - (diff / 2)
        }
    };
    let y = {
        if pos_a.y > pos_b.y {
            let diff = pos_a.y - pos_b.y;
            pos_a.y - (diff / 2)
        } else {
            let diff = pos_b.y - pos_a.y;
            pos_b.y - (diff / 2)
        }
    };
    Position {
        x,
        y
    }
}

fn from(pos_a: &Position, pos_b: &Position) -> Position {
    let x = pos_a.x + pos_b.x;
    let y = pos_a.y + pos_b.y;
    Position { x, y }
}

fn parser(path: &str) -> String {
    std::fs::read_to_string(path).unwrap().trim().to_string()
}

fn parse_lines(input_str: &str) -> HashMap<Id<'_>, Instruction<'_>> {
    let mut instructions: HashMap<Id, Instruction> = HashMap::new();

    for line in input_str.lines() {
        let (location, rest) = line.split_once(" is ").expect("Unexpected string, cannot parse");
        let id = &Id(location);
        let instruction = {
            if rest.contains("at") {
                let (_, tail) = rest.split_once(" ").expect("Unnsupported string");
                let (x, y) = tail.split_once(",").expect("Unnsupported string");                
                Instruction::Location(Position { x: custom_parser(x), y: custom_parser(y) })
            } else if rest.contains("from") {
                let (pos, location_prime) = rest.split_once(" from ").expect("Unnsupported string");
                let (x, y) = pos.split_once(",").expect("Unnsupported string");                
                Instruction::RelativeTo(Position { x: custom_parser(x), y: custom_parser(y) }, Id(location_prime))
            } else if rest.contains("between") {
                let (_, tail) = rest.split_once("etween ").expect("Unnsupported string");
                let (id, id_prime) = tail.split_once(" and ").expect("Unnsupported string");
                Instruction::Between(Id(id), Id(id_prime))
            } else {
                panic!("Unsupported string");
            }
        };
        if instructions.contains_key(id) {
            println!("Duplicate key detected {:?}", id);
        }
        instructions.insert(*id, instruction);
    }

    instructions
}

fn custom_parser(input_str: &str) -> i64 {
    if input_str.contains("+") {
        return input_str[1..].parse::<i64>().unwrap()
    } else if input_str.contains("-") {
        return 0 - input_str[1..].parse::<i64>().unwrap()
    }
    input_str.parse::<i64>().unwrap()
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
struct Id<'a>(&'a str);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Position {
    x: i64,
    y: i64
}

#[derive(Debug)]
enum CalculationResult {
    Success(Position),
    EndlessLoop
}

#[derive(Debug, Clone)]
enum Instruction<'a> {
    Location(Position),
    RelativeTo(Position, Id<'a>),
    Between(Id<'a>, Id<'a>)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_between() {
        assert_eq!(between(&Position { x: 0, y: 0 }, &Position { x: 100, y: 0 }), Position { x: 50, y: 0 });
        assert_eq!(between(&Position { x: -200, y: 0 }, &Position { x: 100, y: 0 }), Position { x: -50, y: 0 });
        assert_eq!(between(&Position { x: 0, y: 100 }, &Position { x: 0, y: -200 }), Position { x: 0, y: -50 });
    }

    #[test]
    fn test_from() {
        assert_eq!(from(&Position { x: 0, y: 0 }, &Position { x: 10, y: 0 }), Position { x: 10, y: 0 });
        assert_eq!(from(&Position { x: -200, y: -200 }, &Position { x: -10, y: -10 }), Position { x: -210, y: -210 });
        assert_eq!(from(&Position { x: 100, y: 100 }, &Position { x: 300, y: -300 }), Position { x: 400, y: -200 });
    }
}