use Waypoint::*;

const WAYPOINTS_SCHEMATIC: [Waypoint; 6] = [
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
];
    

fn main() {
    
    let puzzle_input_string = parser().to_string();
    let slice_ref = &puzzle_input_string;
    let mut program = program_from_string(slice_ref);
    println!("{}", count_steps(&mut program));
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

impl Waypoint {
    fn distance(&self, w: Waypoint) -> u8 {
        let self_index = self.self_index();
        for n in 1..7 {
            let target_index = (n + self_index) % 6;
            if WAYPOINTS_SCHEMATIC[target_index] == w {
                return n as u8
            }
        }
        panic!("Cannot find distance to other color")
    }
    fn self_index(&self) -> usize {
        for index in 0..6 {
            if WAYPOINTS_SCHEMATIC[index] == *self {
                return index
            }
        }
        panic!("Cannot compute distance")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waypoints_from_red() {
        assert_eq!(Waypoint::Red.distance(Waypoint::Orange), 1);
        assert_eq!(Waypoint::Red.distance(Waypoint::Yellow), 2);
        assert_eq!(Waypoint::Red.distance(Waypoint::Red), 6);
    }
    #[test]
    fn waypoints_from_orange() {
        assert_eq!(Waypoint::Orange.distance(Waypoint::Yellow), 1);
        assert_eq!(Waypoint::Orange.distance(Waypoint::Violet), 4);
        assert_eq!(Waypoint::Orange.distance(Waypoint::Red), 5);
        assert_eq!(Waypoint::Orange.distance(Waypoint::Orange), 6);
    }
}

fn count_steps(program: &mut Vec<Waypoint>) -> u32 {
    
    let mut current_color = Waypoint::Red;
    let mut total_steps: u32 = 0;
    let mut program_index = 0;
    let mut waypoint_index = 0;

    'outer: while program_index < program.len() {
        //println!("");
        //println!("--- New iteration --- (program_index {}    currently located at waypoint {:?} self_index {})", program_index, current_color, current_color.self_index());

        let mut index_of_highest_scorer = 1337;
        let mut score_of_highest_scorer = 0;
        for l in program_index..program.len() {
            //println!("Score between index {} color {:?}       index {} color {:?}", current_color.self_index(), program[current_color.self_index()].clone(), l, program[l].clone()); 
            let score = WAYPOINTS_SCHEMATIC[current_color.self_index()].distance(program[l].clone());
            
            if score > score_of_highest_scorer {
                score_of_highest_scorer = score;
                index_of_highest_scorer = l;
                //println!("New high score (!!!) because distance from {:?} to {:?} is score {}", WAYPOINTS_SCHEMATIC[current_color.self_index()].clone(), program[l].clone(), score);
            } else {
                //println!("Dismissing score because distance from {:?} to {:?} is score {}", WAYPOINTS_SCHEMATIC[current_color.self_index()].clone(), program[l].clone(), score);
            }
        }
        if index_of_highest_scorer == 1337 {
            panic!("This should not happen");
        }

        //println!("program before switcheroo {:?}", program);
        //println!("Trading places of program_index {} and index_of_highest_scorer {}", program_index, index_of_highest_scorer);
        let temp_color = program[program_index].clone();
        program[program_index] = program[index_of_highest_scorer].clone();
        program[index_of_highest_scorer] = temp_color;
        //println!("program after switcheroo {:?}", program);

        for n in 1..7 {
            let target_index = (n + waypoint_index) % 6;
            let target_color = WAYPOINTS_SCHEMATIC[target_index].clone();
            
            if program[program_index] == target_color {
                current_color = target_color;                
                program_index = program_index + 1;
                waypoint_index = target_index;
                total_steps = total_steps + n as u32;
                //println!("Walked the distance of {} to target color {:?}", n, current_color);
                continue 'outer
            } else {
                //println!("To go to {:?} from here would yield {}", target_color, n);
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