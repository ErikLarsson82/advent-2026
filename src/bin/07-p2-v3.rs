use std::collections::HashMap;


fn main() {
    let raw_str = parser("puzzle-examples/07-circle.txt");
    let instruction_set: Vec<(Id<'_>, Instruction<'_>)> = parse_lines(&raw_str);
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
    
    let looking_for = Id("B");
    let mut ids_i_need_to_figure_out: Vec<Id> = vec![looking_for];
    let result = figure_out(&instruction_set, &mut known_positions, &mut ids_i_need_to_figure_out);
    println!("Looking for {:?}, result={:?}", looking_for, result);
}

fn figure_out<'a>(instruction_set: &Vec<(Id<'_>, Instruction<'a>)>, known_positions: &mut HashMap<Id<'a>, Position>, ids_i_need_to_figure_out: &mut Vec<Id<'a>>) -> Position {
    
    let next_in_line = ids_i_need_to_figure_out[ids_i_need_to_figure_out.len()-1];
        
    println!("");
    println!("");
    println!("---- Im looking for id={:?}", next_in_line);
    println!("known_positions = {:?}", known_positions);
    println!("ids_i_need_to_figure_out = {:?}", ids_i_need_to_figure_out);

    if next_in_line == Id("D") {
        panic!("assess");
    }

    for (id, instruction) in instruction_set.iter() {
        //println!("Looping over id={:?}", id);
        //if *id == next_in_line {
            println!("");
            println!("Finding any instruction where next_in_line is a part of id={:?} instruction={:?}", id, instruction);
            if *id == next_in_line {
                println!("I have found the exact spec of id={:?} next_in_line={:?}", id, next_in_line);
            }

            match instruction {
                Instruction::Location(_) => {
                    println!("Im simply not relevant (location) to next_in_line");
                },
                Instruction::Between(id_a, id_b) => {
                    if *id_a == next_in_line || *id_b == next_in_line || *id == next_in_line {
                        if known_positions.contains_key(id_a) && known_positions.contains_key(id_b) {
                            println!("I have the between prerequisites for {:?}, calculate it", next_in_line);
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
                            println!("I don't know where they are (before)");
                            println!("known_positions = {:?}", known_positions);
                            println!("ids_i_need_to_figure_out = {:?}", ids_i_need_to_figure_out);
                            if !known_positions.contains_key(id_a) && !ids_i_need_to_figure_out.contains(&id_a) {
                                ids_i_need_to_figure_out.push(*id_a);
                            }
                            if !known_positions.contains_key(id_b) && !ids_i_need_to_figure_out.contains(&id_b) {
                                ids_i_need_to_figure_out.push(*id_b);
                            }
                            println!("I don't know where they are (after)");
                            println!("known_positions = {:?}", known_positions);
                            println!("ids_i_need_to_figure_out = {:?}", ids_i_need_to_figure_out);
                        }
                    } else {
                        println!("Im simply not relevant (between) to next_in_line");
                    }
                },
                Instruction::RelativeTo(pos, id_a) => {
                    if *id_a == next_in_line || *id == next_in_line {
                        if known_positions.contains_key(id_a) {
                            println!("I have the relativeto prerequisites for {:?}, calculate it", next_in_line);
                            println!("before ids_i_need_to_figure_out = {:?}", ids_i_need_to_figure_out);
                            println!("I think imma pop {:?}", ids_i_need_to_figure_out[ids_i_need_to_figure_out.len()-1]);
                            ids_i_need_to_figure_out.pop();
                            println!("after ids_i_need_to_figure_out = {:?}", ids_i_need_to_figure_out);
                            let result = from(pos, known_positions.get(id_a).expect("ID should exist"));
                            if ids_i_need_to_figure_out.len() == 0 {
                                return result
                            }
                            known_positions.insert(next_in_line, result);
                        } else {
                            println!("I need to figure out id_a={:?}", id_a);
                            println!("ids_i_need_to_figure_out = {:?}", ids_i_need_to_figure_out);
                            if !ids_i_need_to_figure_out.contains(&id_a) {
                                println!("Adding to ids_i_need_to_figure_out");
                                ids_i_need_to_figure_out.push(*id_a);
                            } else {
                                println!("Dude i need a circuit breaker here {:?} {:?}", id_a, next_in_line);
                                //*ids_i_need_to_figure_out = ids_i_need_to_figure_out.iter().copied().filter(|x| x != id_a && *x != next_in_line).collect();
                                //ids_i_need_to_figure_out.retain(|x| x != id_a && *x != next_in_line);
                                //hail mary - just pop the one leading me here
                                /*
                                let index_of_current = ids_i_need_to_figure_out.iter().find(|x|x==next_in_line).iter().collect();
                                println!("Index is index_of_current={}", index_of_current);
                                ids_i_need_to_figure_out = ids_i_need_to_figure_out.iter().copied().take(index_of_current).collect();
                                */
                                if let Some(index_of_current) = ids_i_need_to_figure_out.iter().position(|x| *x == next_in_line) {
                                    println!("Index is index_of_current={}", index_of_current);
                                    ids_i_need_to_figure_out.truncate(index_of_current);
                                }
                            }
                            println!("after adding id_a={:?}", id_a);
                            println!("ids_i_need_to_figure_out = {:?}", ids_i_need_to_figure_out);
                        }
                    } else {
                        println!("Im simply not relevant (relativeto) to next_in_line");
                    }
                }
            }
        //}
    }

    //println!("known_positions = {:?}", known_positions);
    //println!("ids_i_need_to_figure_out = {:?}", ids_i_need_to_figure_out);

    //panic!("wat");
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

fn parse_lines<'a>(input_str: &'a str) -> Vec<(Id<'a>, Instruction<'a>)> {
    let mut instructions: Vec<(Id<'a>, Instruction<'a>)> = vec![];

    for line in input_str.lines() {
        let (location, rest) = line.split_once(" is ").expect("Unexpected string, cannot parse");
        let id = &Id(location);
        //let instruction_tuple = {
        if rest.contains("at") {
            let (_, tail) = rest.split_once(" ").expect("Unnsupported string");
            let (x, y) = tail.split_once(",").expect("Unnsupported string");                
            let instr = Instruction::Location(Position { x: custom_parser(x), y: custom_parser(y) });
            instructions.push((*id, instr));
        } else if rest.contains("from") {
            let (pos, location_prime) = rest.split_once(" from ").expect("Unnsupported string");
            let (x, y) = pos.split_once(",").expect("Unnsupported string");                
            let instr = Instruction::RelativeTo(Position { x: custom_parser(x), y: custom_parser(y) }, Id(location_prime));
            instructions.push((*id, instr));
        } else if rest.contains("between") {
            let (_, tail) = rest.split_once("etween ").expect("Unnsupported string");
            let (id_a, id_b) = tail.split_once(" and ").expect("Unnsupported string");
            let instr = Instruction::Between(Id(id_a), Id(id_b));
            instructions.push((*id, instr));
        } else {
            panic!("Unsupported string");
        }
        //};
        //if instructions.contains_key(id) {
        //    println!("Duplicate key detected {:?}", id);
        //}
        //instructions.push(instruction_tuple);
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
