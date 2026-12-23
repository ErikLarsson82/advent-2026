fn main() {
    println!("{}", count_steps(program_from_string("obbvb")));
    println!("{}", count_steps(program_from_string("roygbv")));
    println!("{}", count_steps(program_from_string("vbgyor")));
    println!("{}", count_steps(program_from_string("vvvvvv")));

    println!("Full solution part 1: {}", count_steps(program_from_string(&parser())));
}

#[derive(Debug, PartialEq, Eq, Clone)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

impl From<char> for Waypoint {
    fn from(c: char) -> Self {
        match c {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => panic!("No supporting waypoint found")
        }
    }
}

fn count_steps(program: Vec<Waypoint>) -> u32 {
    
    let waypoints: [Waypoint; 6] = [
        Waypoint::Red,
        Waypoint::Orange,
        Waypoint::Yellow,
        Waypoint::Green,
        Waypoint::Blue,
        Waypoint::Violet
    ];

    let mut total_steps: u32 = 0;
    let mut program_index = 0;
    let mut waypoint_index = 0;

    'outer: while program_index < program.len() {
        for n in 1..7 {
            let target_index = (n + waypoint_index) % 6;
            let target_color = waypoints[target_index].clone();
            
            if program[program_index] == target_color {
                program_index = program_index + 1;
                waypoint_index = target_index;
                total_steps = total_steps + n as u32;
                continue 'outer
            }
        }
        panic!("No match found");
    }
    
    total_steps
}

fn program_from_string(input_str: &str) -> Vec<Waypoint> {
    input_str.chars().map(Waypoint::from).collect()
}

fn parser() -> String {
    std::fs::read_to_string("puzzle-inputs/02.txt").unwrap().trim().to_string()
}