use std::collections::HashSet;

use crate::Operation::*;
use crate::MicrowaveResult::*;

fn main() {
    let mut scores = HashSet::new();
    scores.insert(MicrowaveDisplay::new().0);
    
    recursive_exploration(MicrowaveDisplay::new(), &mut scores);

    let mut sum_of_scores = 0;
    println!("All scores:");
    for score in scores {
        sum_of_scores = sum_of_scores + score;
        print!("{},", score);
    }
    println!("");
    println!("Sum of scores: {}", sum_of_scores);
}

fn _almost_unit_tests_based_on_example_input() {
    let mut mwd = MicrowaveDisplay::new();
    mwd.apply(Append(9));
    mwd.apply(Octal);
    mwd.apply(Backspace);
    assert_eq!(mwd, MicrowaveDisplay(1));

    let mut mwd = MicrowaveDisplay::new();
    mwd.apply(Append(9));
    mwd.apply(Divide(2));
    mwd.apply(Divide(2));
    assert_eq!(mwd, MicrowaveDisplay(2));

    let mut mwd = MicrowaveDisplay::new();
    mwd.apply(Append(9));
    mwd.apply(Divide(2));
    assert_eq!(mwd, MicrowaveDisplay(4));

    let mut mwd = MicrowaveDisplay::new();
    mwd.apply(Append(9));
    mwd.apply(Divide(2));
    assert_eq!(mwd, MicrowaveDisplay(4));
}
fn _one_example() {
    let mut mw = MicrowaveDisplay::new();

    println!("Mw {:?}", mw);
    
    mw.apply(Append(7));

    println!("Mw {:?}", mw);

    mw.apply(Multiply(3));

    println!("Mw {:?}", mw);

    mw.apply(Divide(3));

    println!("Mw {:?}", mw);

    mw.apply(Replace(Interval { from: 7, to: 4 }));

    println!("Mw {:?}", mw);

    mw.apply(Append(2));
    mw.apply(Octal);

    println!("Mw {:?}", mw);

    mw.apply(Backspace);

    println!("Mw {:?}", mw);

    mw.apply(Backspace);

    println!("Mw {:?}", mw);

    mw.apply(Backspace);

    println!("Mw {:?}", mw);
}

static _INSTRUCTION_SET_MINIMAL: [Operation; 2] = [
    Append(5),
    Multiply(2)
];

static _INSTRUCTION_SET_EXAMPLE: [Operation; 6] = [
    Append(9),
    Multiply(9),
    Divide(2),
    Replace(Interval { from: 1, to: 9 }),
    Octal,
    Backspace
];

static INSTRUCTION_SET: [Operation; 9] = [
    Replace(Interval { from: 0, to: 3 }),
    Divide(2),
    Append(9),
    Backspace,
    Octal,
    Multiply(5),
    Replace(Interval { from: 1, to: 9 }),
    Append(4),
    Multiply(7)
];

fn recursive_exploration(mwd_input: MicrowaveDisplay, scores: &mut HashSet<u32>) {
    
    println!("Calling recurse with {:?}", mwd_input);

    for instruction in INSTRUCTION_SET.iter() {
        let mut mwd = MicrowaveDisplay::new();
        mwd.0 = mwd_input.0;

        if let AllGoodMan(value) = mwd.apply(instruction.clone()) {
            if scores.insert(value) {
                //println!("I did insert on {} - keep going baby!", value);
                recursive_exploration(mwd, scores);
            } else {
                //println!("I already found in a previous round, so im ignoring {}", value);
            }
        } else {
            //println!("hasta la vista baby {:?}", instruction.clone());
        }
    }
}

#[derive(Debug, PartialEq)]
struct MicrowaveDisplay(u32);

impl MicrowaveDisplay {
    fn new() -> Self {
        Self(0)
    }
    fn apply(&mut self, op: Operation) -> MicrowaveResult {
        match op {
            Append(v) => {
                let result = is_overflow(apply_as_string(self.0, v));
                if let MicrowaveResult::AllGoodMan(val) = result {
                    self.0 = val
                }
                return result
            },
            Multiply(v) => {
                let result = is_overflow(multiply(self.0, v));
                if let MicrowaveResult::AllGoodMan(val) = result {
                    self.0 = val
                }
                return result
            },
            Divide(v) => {
                let result = is_overflow(divide_with_round_down(self.0, v));
                if let MicrowaveResult::AllGoodMan(val) = result {
                    self.0 = val
                }
                return result
            },
            Replace(i) => {
                let result = is_overflow(replace_with_interval(self.0, i));
                if let MicrowaveResult::AllGoodMan(val) = result {
                    self.0 = val
                }
                return result
            },
            Octal => {
                let result = is_overflow(otto_my_man(self.0));
                if let MicrowaveResult::AllGoodMan(val) = result {
                    self.0 = val
                }
                return result
            },
            Backspace => {
                self.0 = backspace(self.0);
                return MicrowaveResult::AllGoodMan(self.0)
            }
        }
    }
}

enum MicrowaveResult {
    AllGoodMan(u32),
    OverflowResult
}

#[allow(dead_code)]
struct OverflowResult;

#[derive(Clone, Debug)]
enum Operation {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(Interval),
    Octal,
    Backspace
}

#[derive(Clone, Debug)]
struct Interval {
    from: u32,
    to: u32
}

fn is_overflow(value: u32) -> MicrowaveResult {
    if value > 9999 {
        MicrowaveResult::OverflowResult
    } else {
        MicrowaveResult::AllGoodMan(value)
    }
}

fn multiply(current_value: u32, multiplier: u32) -> u32 {
    current_value * multiplier
}

fn apply_as_string(current_value: u32, appending_value: u32) -> u32 {
    if current_value == 0 {
        // replace
        appending_value
    } else {
        // append as string
        let mut value_as_str = current_value.to_string();
        let append_str = appending_value.to_string();
        value_as_str.push_str(&append_str);
        value_as_str.parse::<u32>().unwrap()     
    }
}

fn divide_with_round_down(current_value: u32, division_value: u32) -> u32 {    
    let sum: f64 = current_value as f64 / division_value as f64;
    let sum = sum.floor();
    sum as u32
}

fn replace_with_interval(current_value: u32, interval: Interval) -> u32 {
    //println!("{:?}", current_value.to_string().split(""));
    if current_value == 0 && interval.from == 0 {
        //println!("i need special buddy");
        return interval.to
    }
    let str = current_value.to_string();
    //let chars: Vec<char> = str.chars().collect();
    //println!("chars {:?}", &chars);
    let digits: Vec<u32> = str.chars().map(|c|c.to_digit(10).unwrap()).collect();
    //println!("digitas {:?}", &digits);
    let replaced_digits: Vec<u32> = digits.iter()
        .map(|d| {
            if *d == interval.from {
                interval.to
            } else {
                *d
            }
        }).collect();

    //println!("REPLICATO digitas {:?}", &replaced_digits);
    
    parse_a_vec_32_to_a_nice_little_u32(replaced_digits)
}

fn otto_my_man(current_value: u32) -> u32 {
    format!("{current_value:o}").parse::<u32>().unwrap()
}

fn backspace(current_value: u32) -> u32 {
    let str = current_value.to_string();
    let digits: Vec<u32> = str.chars().map(|c|c.to_digit(10).unwrap()).collect();   
    // println!("digitas {:?}", digits);
    
    if digits.len() > 1 {
        let my_slice = &digits[..&digits.len()-1];
        // println!("slice {:?}", &my_slice);
        parse_a_vec_32_to_a_nice_little_u32(my_slice.to_vec())
    } else {
        0
    }
}

fn parse_a_vec_32_to_a_nice_little_u32(input: Vec<u32>) -> u32 {
    let mut final_result = String::new();
    for d in input.iter() {
        final_result.push_str(&d.to_string());
    }
    final_result.parse().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn microwave_oven() {
        let mut mw = MicrowaveDisplay::new();
        assert_eq!(mw, MicrowaveDisplay(0));
        
        mw.apply(Append(7));
        assert_eq!(mw, MicrowaveDisplay(7));

        mw.apply(Append(7));
        assert_eq!(mw, MicrowaveDisplay(77));

        mw.apply(Multiply(2));
        assert_eq!(mw, MicrowaveDisplay(154));

        mw.apply(Divide(3));
        assert_eq!(mw, MicrowaveDisplay(51));

        mw.apply(Replace(Interval { from: 1, to: 4 }));
        assert_eq!(mw, MicrowaveDisplay(54));

        mw.apply(Replace(Interval { from: 4, to: 2 }));
        mw.apply(Replace(Interval { from: 5, to: 4 }));
        mw.apply(Octal);
        assert_eq!(mw, MicrowaveDisplay(52));

        mw.apply(Backspace);
        assert_eq!(mw, MicrowaveDisplay(5));

        mw.apply(Backspace);
        assert_eq!(mw, MicrowaveDisplay(0));

        mw.apply(Backspace);
        assert_eq!(mw, MicrowaveDisplay(0));
    }

    #[test]
    fn apply_stuff() {
        assert_eq!(apply_as_string(0, 7), 7);
        assert_eq!(apply_as_string(7, 7), 77);
    }

    #[test]
    fn round_down_stuff() {
        assert_eq!(divide_with_round_down(118, 7), 16);
        assert_eq!(divide_with_round_down(16, 7), 2);
        assert_eq!(divide_with_round_down(154, 3), 51);
        assert_eq!(divide_with_round_down(5, 2), 2);
    }

    #[test]
    fn replace_stuff() {
        assert_eq!(replace_with_interval(101, Interval { from: 1, to: 8}), 808);
        assert_eq!(replace_with_interval(101, Interval { from: 0, to: 3}), 131);
        assert_eq!(replace_with_interval(0, Interval { from: 0, to: 8}), 8);
    }

    #[test]
    fn octo_stuff() {
        assert_eq!(otto_my_man(123), 173);
        assert_eq!(otto_my_man(173), 255);
    }

    #[test]
    fn backspace_stuff() {
        assert_eq!(backspace(13), 1);
        assert_eq!(backspace(31), 3);
        assert_eq!(backspace(1), 0);
        assert_eq!(backspace(9), 0);
        assert_eq!(backspace(0), 0);
    }
}
