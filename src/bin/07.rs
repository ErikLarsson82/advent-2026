use std::collections::HashMap;


fn main() {
    let raw_str = parser("puzzle-inputs/07.txt");
    let mut instruction_set: HashMap<&str, Instruction> = parse_lines(&raw_str);
    let mut values: HashMap<&str, Position> = HashMap::new();

    //println!("Testing {}", instruction_set.contains_key("Butthurt"));
    'mainloop: loop {
        let mut stored_id: Option<(&str, &Instruction)> = None;
        'subloop: for (id, instruction) in &instruction_set {
            if is_eligble(instruction, &values) {
                stored_id = Some((id, instruction));
                break 'subloop;
            }
        }
        if let Some((id, instruction)) = stored_id {
            //println!("I dealing with id={}", id);

            match instruction {
                Instruction::Location(position) => {
                    values.insert(id, *position);
                },
                Instruction::Between(id_from, id_to) => {
                    let result = between(values.get(id_from.0).expect("Wrong"), values.get(id_to.0).expect("Wrong"));
                    values.insert(id, result);
                },
                Instruction::RelativeTo(pos, id_prime) => {
                    let result = from(pos, values.get(id_prime.0).expect("Wrong"));
                    values.insert(id, result);
                }
            }

            if id == "X" {
                println!("X is {:?}", values.get(id).unwrap());
                panic!("The good kind");
            }
            if id == "VJRBK" {
                println!("VJRBK is {:?}", values.get(id).unwrap());
                panic!("The good kind");
            }
            // println!("{}", id);
            instruction_set.remove(id);
            continue 'mainloop;
        }
        break 'mainloop;
    }

    //println!("instruction_set {:?}", instruction_set);
    //println!("values {:?}", values);
    //println!("X {:?}", values.get("X").unwrap());
}

fn is_eligble(instruction: &Instruction, values: &HashMap<&str, Position>) -> bool {
    match instruction {
        Instruction::Location(_) => true,
        Instruction::Between(id, id_prime) => {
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

fn parse_lines(input_str: &str) -> HashMap<&str, Instruction<'_>> {
    let mut instructions: HashMap<&str, Instruction> = HashMap::new();

    for line in input_str.lines() {
        let (location, rest) = line.split_once(" is ").expect("Unexpected string, cannot parse");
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
        instructions.insert(location, instruction);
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

#[derive(Debug, Clone)]
struct Id<'a>(&'a str);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Position {
    x: i64,
    y: i64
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