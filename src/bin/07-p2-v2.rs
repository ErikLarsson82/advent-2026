use std::collections::HashMap;


fn main() {
    let raw_str = parser("puzzle-inputs/07.txt");
    let instruction_set: HashMap<Id, Instruction> = parse_lines(&raw_str);
    let mut known_positions: HashMap<Id, Position> = HashMap::new();

    for (id, instruction) in instruction_set.clone() {
        match instruction {
            Instruction::Location(pos) => {
                known_positions.insert(id, pos);
            },
            Instruction::Between(_, _) => {},
            Instruction::RelativeTo(_, _) => {}
        }
    }
    
    let looking_for = Id("CS");
    let mut ids_i_need_to_figure_out: Vec<Id> = vec![looking_for];
    let result = figure_out(&instruction_set, &mut known_positions, &mut ids_i_need_to_figure_out);
    println!("Looking for {:?}, result={:?}", looking_for, result);
}

fn figure_out<'a>(instruction_set: &HashMap<Id<'a>, Instruction<'a>>, known_positions: &mut HashMap<Id<'a>, Position>, ids_i_need_to_figure_out: &mut Vec<Id<'a>>) -> Position {
    
    let next_in_line = ids_i_need_to_figure_out[ids_i_need_to_figure_out.len()-1];
        
    println!("Im looking for id={:?}", next_in_line);

    if instruction_set.get(&next_in_line).is_none() {
        println!("Im done, here is DKV = {:?}", known_positions.get(&Id("DKV")).unwrap_or(&Position { x: -1, y: -1 }));
        println!("Im done, here is MJDH = {:?}", known_positions.get(&Id("MJDH")).unwrap_or(&Position { x: -1, y: -1 }));
        println!("Im done, here is DNN = {:?}", known_positions.get(&Id("DNN")).unwrap_or(&Position { x: -1, y: -1 }));
    }

    match instruction_set.get(&next_in_line).expect("ID should be here") {
        Instruction::Location(_) => panic!("This should already be solved"),
        Instruction::Between(id_a, id_b) => {
            if known_positions.contains_key(id_a) && known_positions.contains_key(id_b) {
                println!("I have the prerequisites for {:?}, calculate it", next_in_line);
                println!("before ids_i_need_to_figure_out = {:?}", ids_i_need_to_figure_out);
                println!("I think imma pop {:?}", ids_i_need_to_figure_out[ids_i_need_to_figure_out.len()-1]);
                ids_i_need_to_figure_out.pop();
                println!("after ids_i_need_to_figure_out = {:?}", ids_i_need_to_figure_out);
                let result = between(known_positions.get(id_a).expect("ID should exist"), known_positions.get(id_b).expect("ID should exist"));
                if ids_i_need_to_figure_out.len() == 0 {
                    return result
                }
                known_positions.insert(next_in_line, result);
            } else {
                if !known_positions.contains_key(id_a) && !ids_i_need_to_figure_out.contains(&id_a) {
                    ids_i_need_to_figure_out.push(*id_a);
                }
                if !known_positions.contains_key(id_b) && !ids_i_need_to_figure_out.contains(&id_b) {
                    ids_i_need_to_figure_out.push(*id_b);
                }
            }
        },
        Instruction::RelativeTo(pos, id_a) => {
            if known_positions.contains_key(id_a) {
                println!("I have the prerequisites for {:?}, calculate it", next_in_line);
                println!("before ids_i_need_to_figure_out = {:?}", ids_i_need_to_figure_out);
                println!("I think imma pop {:?}", ids_i_need_to_figure_out[ids_i_need_to_figure_out.len()-1]);
                ids_i_need_to_figure_out.pop();
                println!("after ids_i_need_to_figure_out = {:?}", ids_i_need_to_figure_out);
                let result = from(pos, known_positions.get(id_a).expect("ID should exist"));
                if ids_i_need_to_figure_out.len() == 0 {
                    return result
                }
                known_positions.insert(next_in_line, result);
            } else if !ids_i_need_to_figure_out.contains(&id_a) {
                ids_i_need_to_figure_out.push(*id_a);
            }
        }
    }

    println!("known_positions = {:?}", known_positions);
    println!("ids_i_need_to_figure_out = {:?}", ids_i_need_to_figure_out);

    return figure_out(instruction_set, known_positions, ids_i_need_to_figure_out);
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

#[derive(Debug, Clone)]
enum Instruction<'a> {
    Location(Position),
    RelativeTo(Position, Id<'a>),
    Between(Id<'a>, Id<'a>)
}
