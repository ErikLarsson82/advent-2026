use advent_2026::standard_parser;

fn main() {
    let input_str = standard_parser("puzzle-inputs/11.txt");
    let instructions = parse_instructions(&input_str);
    
    let mut twenty_twenty_six_found = 0;

    let span = 10_000_000;
    for i in (314_245_433-span)..(314_245_433+span) {
        let mut acc: i64 = i;

        
        for instruction in &instructions {
            //println!("Perform instruction = {:?}", instruction);
            acc = maybe_perform_register_operation(&acc, &instruction);
        }

        if acc == 2026 {
            twenty_twenty_six_found += 1;
        }

        //println!("For index={}, register holds: {}", i, acc);
    }

    println!("Amount found = {}", twenty_twenty_six_found);
}

fn parse_instructions(input_str: &str) -> Vec<Instruction> {
    let mut instructions = vec![];

    for line in input_str.trim().lines() {
        let (_, content) = line.trim().split_once("acc = ").expect("Need preamble text");
        let combined_content = match content.split_once(" if ") {
            Some(inside_content) => {
                let (arithmetic, condition) = inside_content;
                //println!("arith={} con={}", arithmetic, condition);
                (arithmetic, Some(condition))
            },
            None => {
                let arithmetic = content;
                //println!("arith={} alone", arithmetic);
                (arithmetic, None)
            },
        };
        let parts: Vec<&str> = combined_content.0.split(" ").collect();
        let [operand_a, sign, operand_b] = parts[..] else {
            panic!("Needs three arguments");
        };
        let condition = {
            if let Some(condition_content) = combined_content.1 {
                let parts: Vec<&str> = condition_content.split(" ").collect();
                let [operand_a, comparator, operand_b] = parts[..] else {
                    panic!("Needs three arguments");
                };
                Some(Condition { operand_a: Operand::from(operand_a), operand_b: Operand::from(operand_b), operator: Comparator::from(comparator) })
            } else {
                None
            }
            
        };
        instructions.push(
            Instruction {
                arithmetic: Arithmetic { operand_a: Operand::from(operand_a), sign: Sign::from(sign), operand_b: Operand::from(operand_b) },
                condition
            }
        );
    }

    instructions
}

// Accumulator is a placeholder that means "use the otherwise provided accumulator value"
#[derive(Debug, Copy, Clone)]
enum Operand {
    Accumulator, 
    Value(i64)
}

impl Operand {
    fn from(input_str: &str) -> Self {
        if input_str == "acc" {
            Operand::Accumulator
        } else if let Some(value) = input_str.strip_prefix('-') {
            Operand::Value(
                0 - value.parse::<i64>().unwrap()
            )
        } else {
            Operand::Value(
                input_str.parse::<i64>().unwrap()
            )
        }
        
    }
    fn select_value(&self, potential_acc: &i64) -> i64 {
        match self {
            Operand::Accumulator => *potential_acc,
            Operand::Value(value) => *value
        }
    }
}

#[derive(Debug, Copy, Clone)]
struct Instruction {
    arithmetic: Arithmetic,
    condition: Option<Condition>
}

#[derive(Debug, Copy, Clone)]
struct Condition {
    operand_a: Operand,
    operand_b: Operand,
    operator: Comparator
}

#[derive(Debug, Copy, Clone)]
enum Comparator {
    LessThan, // <
    MoreThan //  >
}

impl Comparator {
    fn from(input_str: &str) -> Self {
        match input_str {
            "<" => Comparator::LessThan,
            ">" => Comparator::MoreThan,
            _ => panic!("Unknown char")
        }
    }
}

#[derive(Debug, Copy, Clone)]
struct Arithmetic {
    operand_a: Operand,
    operand_b: Operand,
    sign: Sign
}

#[derive(Debug, Copy, Clone)]
enum Sign {
    Plus,
    Minus
}

impl Sign {
    fn from(input_str: &str) -> Self {
        match input_str {
            "+" => Self::Plus,
            "-" => Self::Minus,
            _ => panic!("Unsupported character")
        }
    }
}

fn maybe_perform_register_operation(acc: &i64, instruction: &Instruction) -> i64 {
    if let Some(condition) = instruction.condition {
        let comparator_a = condition.operand_a.select_value(acc);
        let comparator_b = condition.operand_b.select_value(acc);
    
        match condition.operator {
            Comparator::LessThan => {
                if !(comparator_a < comparator_b) {
                    return *acc
                }
            },
            Comparator::MoreThan => {
                if !(comparator_a > comparator_b) {
                    return *acc
                }
            }
        }
    }
    let value_a = instruction.arithmetic.operand_a.select_value(acc);
    let value_b = instruction.arithmetic.operand_b.select_value(acc);
    
    let result = match instruction.arithmetic.sign {
        Sign::Plus => value_a + value_b,
        Sign::Minus => value_a - value_b,
    };
    
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn some_direction() {
        assert_eq!(
            maybe_perform_register_operation(&100, &Instruction {
                arithmetic: Arithmetic { operand_a: Operand::Value(10), sign: Sign::Minus, operand_b: Operand::Accumulator },
                condition: None
            }),
            -90
        );
    }

    #[test]
    fn another_direction() {
        assert_eq!(
            maybe_perform_register_operation(&11, &Instruction {
                arithmetic: Arithmetic { operand_a: Operand::Accumulator, sign: Sign::Plus, operand_b: Operand::Value(-3) },
                condition: None
            }),
            8
        );
    }

    #[test]
    fn more_direction() {
        assert_eq!(
            maybe_perform_register_operation(&8, &Instruction {
                arithmetic: Arithmetic { operand_a: Operand::Value(93), sign: Sign::Minus, operand_b: Operand::Accumulator },
                condition: None
            }),
            85
        );
    }
}