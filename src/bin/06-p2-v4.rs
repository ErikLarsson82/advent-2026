use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::Write as _;
use advent_2026::transformer::{transform_matrix_flip_horizontal, transform_matrix_flip_vertical, transform_matrix_rotation};

use crate::Spot::*;

/// Set to true to get the debug output from `generate` back
/// (it will scroll and garble the animation).
const DEBUG: bool = false;
/// Delay between animation frames in `generate`. 0 = as fast as possible.
const FRAME_DELAY_MS: u64 = 0;

macro_rules! debug {
    ($($arg:tt)*) => {
        if DEBUG {
            println!($($arg)*);
        }
    };
}

static _CONNECTIONS_SIMPLE: &str = r#"
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"#;

static _CONNECTIONS: &str = r#"
1-2,5
2-1,3,6
3-2,7,4
4-3,8
5-1,6,9
6-2,5,7,10
7-3,6,8,11
8-4,7,12
9-5,10,13
10-6,9,11,14
11-7,10,12,15
12-8,11,16
13-9,14
14-10,13,15
15-11,14,16
16-12,15
"#;

/*
    This actually rotates and flips a 3x3 grid
    - Next is to try a 4x4
*/

fn main() {
    solve();
}

fn _four_by_four_experiment() {
    let mut cartesian_coordinate_system: HashMap<Id, Position> = HashMap::new();

    for y in 0..4 {
        for x in 0..4 {
            let id = (4*y) + x + 1;
            cartesian_coordinate_system.insert(Id(id), Position { x, y });
        }
    }

    let (width, height) = find_size(cartesian_coordinate_system.clone());
    if width != height {
        panic!("Not square");
    }

    print_inverted(cartesian_coordinate_system.clone());

    for _ in 0..3 {
        for (id, position) in cartesian_coordinate_system.clone() {
            let (x, y) = transform_matrix_rotation((position.x as u16, position.y as u16), width);
            cartesian_coordinate_system.insert(id, Position { x, y });
        }

        print_inverted(cartesian_coordinate_system.clone());
    }

    for (id, position) in cartesian_coordinate_system.clone() {
        let (x, y) = transform_matrix_flip_vertical((position.x as u16, position.y as u16), width);
        cartesian_coordinate_system.insert(id, Position { x, y });
    }
    
    print_inverted(cartesian_coordinate_system.clone());

    for (id, position) in cartesian_coordinate_system.clone() {
        let (x, y) = transform_matrix_flip_horizontal((position.x as u16, position.y as u16), width);
        cartesian_coordinate_system.insert(id, Position { x, y });
    }

    print_inverted(cartesian_coordinate_system.clone());
}

fn solve() {
    let light_grid: HashMap<Id, Vec<Id>> = parse_connections();

    let mut cartesian_coordinate_system: HashMap<Id, Position> = generate(light_grid);

    find_solution(&mut cartesian_coordinate_system);
}

fn parse_connections() -> HashMap<Id, Vec<Id>> {
    let mut hash_map: HashMap<Id, Vec<Id>> = HashMap::new();

    let mut mutate = |from, to| {
        hash_map.entry(from).and_modify(|v| {
            if !v.iter().any(|i| *i == to) {
                v.push(to)
            }
        }).or_insert(vec![to]);
    };
    // parser("puzzle-inputs/06.txt")
    // CONNECTIONS
    for connection_str in parser("puzzle-inputs/06.txt").trim().lines().into_iter() {
        let (from_str, to_csv) = connection_str.trim().split_once("-").expect("Expecting only one dash (-)");
        
        for to_str in to_csv.trim().split(",") {
            let from = from_str.parse::<u16>().expect("Must be u16");
            let to = to_str.parse::<u16>().expect("Must be u16");
            
            mutate(Id(from), Id(to));
            mutate(Id(to), Id(from));  
        }
    }

    for entry in hash_map.clone().into_iter() {
        println!("Entry: {:?}", entry);
    }

    hash_map
}

fn find_solution(cartesian_coordinate_system: &mut HashMap<Id, Position>) {
    let size = 41;
    for _ in 0..5 {
        for (id, position) in cartesian_coordinate_system.clone() {
            let (x, y) = transform_matrix_rotation((position.x as u16, position.y as u16), size);
            cartesian_coordinate_system.insert(id, Position { x, y });
        }
        println!("After cw rotation");
        print_inverted(cartesian_coordinate_system.clone());
        check_solution(cartesian_coordinate_system.clone());

        // switch
        for (id, position) in cartesian_coordinate_system.clone() {
            let (x, y) = transform_matrix_flip_vertical((position.x as u16, position.y as u16), size);
            cartesian_coordinate_system.insert(id, Position { x, y });
        }
        println!("After vertical flip");
        print_inverted(cartesian_coordinate_system.clone());
        check_solution(cartesian_coordinate_system.clone());

        for (id, position) in cartesian_coordinate_system.clone() {
            let (x, y) = transform_matrix_flip_vertical((position.x as u16, position.y as u16), size);
            cartesian_coordinate_system.insert(id, Position { x, y });
        }
        // switch back

        // switch
        for (id, position) in cartesian_coordinate_system.clone() {
            let (x, y) = transform_matrix_flip_horizontal((position.x as u16, position.y as u16), size);
            cartesian_coordinate_system.insert(id, Position { x, y });
        }

        println!("After horizontal flip");
        print_inverted(cartesian_coordinate_system.clone());
        check_solution(cartesian_coordinate_system.clone());
        
        for (id, position) in cartesian_coordinate_system.clone() {
            let (x, y) = transform_matrix_flip_horizontal((position.x as u16, position.y as u16), size);
            cartesian_coordinate_system.insert(id, Position { x, y });
        }
        // switch back
    }
}

fn generate(light_grid: HashMap<Id, Vec<Id>>) -> HashMap<Id, Position> {
    let mut cartesian_flipped_coordinate_system: HashMap<Position, Spot> = HashMap::new();

    //let size = 41;
    //let size = 41;
    let size = 41;

    for y in 0..size {
        for x in 0..size {
            cartesian_flipped_coordinate_system.insert(Position { x, y }, Spot::Unexplored);
        }
    }

    // ------------------- find corner Bravo: Bootstrapper B.O.B -------------------
    let mut corners = vec![];
    for light in light_grid.clone() {
        let (id, connections) = light;
        debug!("Checking light={:?}", id);
        if connections.len() == 2 {
            corners.push(id);
        }
    }
    debug!("Bravo: Bootstrapper B.O.B");
    debug!("Corners {:?}", corners);
    for corner_id in corners.iter().take(1) {
        debug!("Dealing with corner {:?}... inserting...", corner_id);
        // This will henceforth be origo
        cartesian_flipped_coordinate_system.insert(Position { x: 0, y: 0 }, Spot::Explored(*corner_id));

        // Might as well place the spots next to it
        let connections = light_grid.get(corner_id).expect("This must exist");

        for (index, connection_id) in connections.iter().enumerate() {
            debug!("Im connected to {:?} ... inserting...", connection_id);

            // First will henceforth be east, second is south
            let pos = {
                if index == 0 {
                    Position { x: 1, y: 0 }
                } else {
                    Position { x: 0, y: 1 }
                }
            };
            cartesian_flipped_coordinate_system.insert(pos, Explored(*connection_id));
        }
    }

    // Clear once and hide the cursor; each frame then just overwrites the previous one
    print!("\x1b[2J\x1b[?25l");

    // Find any spot with 2 known neigbors that is not placed yet and deal with it
    'metaiteration: loop {
        debug!("");
        debug!("Board before");
        print(cartesian_flipped_coordinate_system.clone(), size);
        if FRAME_DELAY_MS > 0 {
            std::thread::sleep(std::time::Duration::from_millis(FRAME_DELAY_MS));
        }
        
        // Delta rule
        {
            debug!("Delta rule ---");
            for (position, spot) in cartesian_flipped_coordinate_system.clone() {
                if let Unexplored = spot {
                    // check my neighbors                
                    let mut found: Vec<Id> = vec![];

                    if position.x > 0 && let Some(value) = cartesian_flipped_coordinate_system.get(&Position { x: position.x - 1, y: position.y }) {
                        if let Explored(id) = value {
                            found.push(*id);
                        }
                    }
                    if let Some(value) = cartesian_flipped_coordinate_system.get(&Position { x: position.x + 1, y: position.y }) {
                        if let Explored(id) = value {
                            found.push(*id);
                        }
                    }
                    if position.y > 0 && let Some(value) = cartesian_flipped_coordinate_system.get(&Position { x: position.x, y: position.y - 1 }) {
                        if let Explored(id) = value {
                            found.push(*id);
                        }
                    }
                    if let Some(value) = cartesian_flipped_coordinate_system.get(&Position { x: position.x, y: position.y + 1 }) {
                        if let Explored(id) = value {
                            found.push(*id);
                        }
                    }
                    // debug!("Im at pos={:?} and im checking my neigbors - found={:?}", position, found);
                    if found.len() == 2 {
                        debug!("Imma search light spec for someone that has both neigbors pos={:?}", position);

                        'connectionchecker: for (id, connections) in light_grid.clone() {
                            if connections.contains(&found[0]) && connections.contains(&found[1]) {
                                debug!("id={:?} has connections", id);

                                for (_, spot) in cartesian_flipped_coordinate_system.clone() {
                                    if let Explored(id_prime) = spot {
                                        if id == id_prime {
                                            debug!("Skipping insert of id={:?} because its already placed", id);
                                            continue 'connectionchecker;
                                        }
                                    }
                                    
                                }

                                if let Some(value) = cartesian_flipped_coordinate_system.get(&position) {
                                    match value {
                                        Unexplored => {
                                            debug!("unexplored id={:?} inserting...", id);
                                            cartesian_flipped_coordinate_system.insert(position, Explored(id));
                                        },
                                        Explored(_) => {
                                            debug!("already inserted id={:?}", id);
                                        }
                                    }
                                } else {
                                    debug!("id={:?} ignored weird pos", id);
                                }
                            }
                            
                        }
                        continue 'metaiteration;
                    }
                }
            }
        }

        // Gamma rule
        {
            // Jag har en siffra och en möjlighet
            debug!("Gamma rule ---");
            for (position, spot) in cartesian_flipped_coordinate_system.clone() {
                match spot {
                    Explored(id) => {
                        let mut options: Vec<Position> = vec![];
                        let mut seen: Vec<(Position, Id)> = vec![];

                        let mut neigbors = vec![
                            Position { x: position.x + 1, y: position.y },
                            Position { x: position.x, y: position.y + 1 }
                        ];
                        if position.x > 0 {
                            neigbors.push(Position { x: position.x - 1, y: position.y });
                        }
                        if position.y > 0 {
                            neigbors.push(Position { x: position.x, y: position.y - 1 });
                        }
                        neigbors.iter().for_each(|neig| {
                            if let Some(value) = cartesian_flipped_coordinate_system.get(neig) {
                                match value {
                                    Unexplored => {
                                        options.push(*neig);
                                    },
                                    Explored(id) => {
                                        seen.push((*neig, *id));
                                    }
                                }
                            }
                        });

                        /*
                        if position.x > 0 && let Some(value) = cartesian_flipped_coordinate_system.get(&Position { x: position.x - 1, y: position.y }) {
                            match value {
                                Unexplored => {
                                    options.push(position);    
                                },
                                Explored(id) => {
                                    seen.push(*id);
                                }
                            }
                        }
                        if let Some(value) = cartesian_flipped_coordinate_system.get(&Position { x: position.x + 1, y: position.y }) {
                            match value {
                                Unexplored => {
                                    options.push(position);    
                                },
                                Explored(id) => {
                                    seen.push(*id);
                                }
                            }
                        }
                        if position.y > 0 && let Some(value) = cartesian_flipped_coordinate_system.get(&Position { x: position.x, y: position.y - 1 }) {
                            match value {
                                Unexplored => {
                                    options.push(position);    
                                },
                                Explored(id) => {
                                    seen.push(*id);
                                }
                            }
                        }
                        if let Some(value) = cartesian_flipped_coordinate_system.get(&Position { x: position.x, y: position.y + 1 }) {
                            match value {
                                Unexplored => {
                                    options.push(position);    
                                },
                                Explored(id) => {
                                    seen.push(*id);
                                }
                            }
                        }
                        */
                        debug!("id={:?} has {} viable options", id, options.len());
                        if options.len() == 1 {
                            debug!("i have only one option, but check my connections");
                            if let Some(connections) = light_grid.get(&id) {
                                debug!("options = {:?}" , options);
                                debug!("connections = {:?}" , connections);
                                debug!("Seen = {:?}" , seen);

                                let viable_connections: Vec<Id> = connections.iter().filter(|c| !seen.iter().any(|see| c.0 == see.1.0)).cloned().collect();

                                if viable_connections.len() != 1 {
                                    panic!("At the disco, this should be one!");
                                }
                                debug!("Imma place id={:?} at pos={:?}... inserting... ", viable_connections[0], options[0]);

                                cartesian_flipped_coordinate_system.insert(options[0], Explored(viable_connections[0]));
                                continue 'metaiteration;
                            }
                        }
                    },
                    Unexplored => {}
                }
            }
        }
        
        debug!("Boostrap is done, and delta and gamma yields no results - we are done");
        break;
    }

    print(cartesian_flipped_coordinate_system.clone(), size);
    print!("\x1b[?25h"); // show the cursor again
    println!();

    // the rest of the fucking owl

    let mut cartesian_coordinate_system: HashMap<Id, Position> = HashMap::new();

    for (position, spot) in cartesian_flipped_coordinate_system {
        match spot {
            Explored(id) => {
                cartesian_coordinate_system.insert(id, position);
            },
            Unexplored => {
                panic!("All should be explored at this point");
            }
        }
    }
    cartesian_coordinate_system
}

fn _generate_six_first(_light_grid: HashMap<Id, Vec<Id>>, _cartesian_coordinate_system: &mut HashMap<Id, Position>) {
    let mut connections: Vec<(usize, Id)> = vec![];
    for light in _light_grid.clone() {
        connections.push((light.1.len(), light.0));
    }
    connections.sort_by(|a,b| b.0.cmp(&a.0));
    println!("connections {:?}", connections);
    let (head, _) = connections.split_at(1);
    let (_, id) = head[0];
    println!("highest ranking - im inserting {:?}", head);
    _cartesian_coordinate_system.insert(id, Position { x: 1, y: 1 });

}

fn _generate_hardcoded() -> HashMap<Id, Position> {
    let mut cartesian_coordinate_system: HashMap<Id, Position> = HashMap::new();

    cartesian_coordinate_system.insert(Id(4), Position { x: 0, y: 0 });
    cartesian_coordinate_system.insert(Id(9), Position { x: 1, y: 0 });
    cartesian_coordinate_system.insert(Id(2), Position { x: 2, y: 0 });

    cartesian_coordinate_system.insert(Id(1), Position { x: 0, y: 1 });
    cartesian_coordinate_system.insert(Id(6), Position { x: 1, y: 1 });
    cartesian_coordinate_system.insert(Id(5), Position { x: 2, y: 1 });

    cartesian_coordinate_system.insert(Id(3), Position { x: 0, y: 2 });
    cartesian_coordinate_system.insert(Id(8), Position { x: 1, y: 2 });
    cartesian_coordinate_system.insert(Id(7), Position { x: 2, y: 2 });

    cartesian_coordinate_system
}

fn find_size(cartesian_coordinate_system: HashMap<Id, Position>) -> (u16, u16) {
    let mut max_x = 0;
    let mut max_y = 0;
    for (_, pos) in cartesian_coordinate_system {
        if pos.x > max_x {
            max_x = pos.x
        }
        if pos.y > max_y {
            max_y = pos.y
        }
    }
    (max_x+1, max_y+1)
}

fn check_solution(cartesian_coordinate_system: HashMap<Id, Position>) {
    
    let diff_x: i16 = 47 - cartesian_coordinate_system.get(&Id(1)).expect("It must be here").x as i16;
    let diff_y: i16 = 30 - cartesian_coordinate_system.get(&Id(1)).expect("It must be here").y as i16;

    println!("I must move the whole diff_x={} and diff_y={} to align id 1", diff_x, diff_y);
        
    let relevant = vec![Id(1), Id(2), Id(3), Id(2026)];

    let mut two_is_correct = false;
    let mut three_is_correct = false;

    relevant.iter().for_each(|id| {
        let old_x = cartesian_coordinate_system.get(id).expect("It must be here").x;
        let old_y = cartesian_coordinate_system.get(id).expect("It must be here").y;
        let sum_x: i16 = old_x as i16 + diff_x;
        let sum_y: i16 = old_y as i16 + diff_y;
        println!("I have moved id={:?} to sum_x={} sum_y={}", id, sum_x, sum_y);

        if *id == Id(2) && sum_x == 29 && sum_y == 59 {
            two_is_correct = true
        }
        if *id == Id(3) && sum_x == 56 && sum_y == 35 {
            three_is_correct = true
        }
    });

    if two_is_correct && three_is_correct {
        let old_x = cartesian_coordinate_system.get(&Id(2026)).expect("It must be here").x;
        let old_y = cartesian_coordinate_system.get(&Id(2026)).expect("It must be here").y;
        let sum_x: i16 = old_x as i16 + diff_x;
        let sum_y: i16 = old_y as i16 + diff_y;
        println!("------------------------------ this one right here officer six seeeeven x={} y={}", sum_x, sum_y);
        panic!("The good kind");
    }
}

fn print_inverted(cartesian_coordinate_system: HashMap<Id, Position>) {
    let (width, height) = find_size(cartesian_coordinate_system.clone());
    if width != height {
        panic!("Not square");
    }
    for y in 0..height {
        let mut tmp_line = String::new();
        for x in 0..width {
            let char = {
                if let Some(value) = cartesian_coordinate_system.clone().into_iter().find(|(_,pos)|pos.x == x && pos.y == y) {
                    if value.0.0 > 9 {
                        &String::from("+").to_string()
                    } else {
                        &String::from(value.0.0.to_string()).to_string()
                    }
                } else {
                    &String::from("-").to_string()
                }
            };
            tmp_line.push_str(char);
        }
        println!("{}", tmp_line);
    }
    println!("");    
}

/// Draws a frame in place: builds the whole frame in one String, moves the
/// cursor home instead of clearing, and writes it with a single flush.
fn print(cartesian_coordinate_system: HashMap<Position, Spot>, size: u16) {
    const CELL: usize = 7; // ids go up to 4 digits (41*41), so 5 leaves at least one space
    let mut frame = String::with_capacity((size as usize * CELL + 4) * size as usize + 8);
    frame.push_str("\x1b[H"); // cursor to top-left, no clear
    for y in 0..size {
        for x in 0..size {
            match cartesian_coordinate_system.get(&Position { x, y }) {
                Some(Explored(id)) => write!(frame, "{:>CELL$}", id.0).unwrap(),
                Some(_) => write!(frame, "{:>CELL$}", "?").unwrap(),
                None => write!(frame, "{:>CELL$}", "-").unwrap(),
            }
        }
        frame.push_str("\x1b[K\n"); // clear rest of line
    }
    frame.push_str("\x1b[J"); // clear anything below the frame

    let mut out = std::io::stdout().lock();
    out.write_all(frame.as_bytes()).unwrap();
    out.flush().unwrap();
}

/// Old version: clears the whole screen and prints line by line (flickers).
fn _print_clearscreen(cartesian_coordinate_system: HashMap<Position, Spot>, size: u16) {
    clearscreen::clear().expect("failed to clear screen");
    for y in 0..size {
        let mut tmp_line = String::new();
        for x in 0..size {
            let char = {
                if let Some(spot) = cartesian_coordinate_system.get(&Position { x, y }) {
                    if let Explored(id) = spot {
                        if id.0 > 9 {
                            &String::from(" ".to_owned() + &id.0.to_string()).to_string()
                        } else {
                            &String::from("  ".to_owned() + &id.0.to_string()).to_string()
                        }
                    } else {
                        &String::from("  ?").to_string()    
                    }
                } else {
                    &String::from("  -").to_string()
                }
            };
            tmp_line.push_str(char);
        }
        println!("{}", tmp_line);
    }
    println!("");    
}

fn parser(path: &str) -> String {
    std::fs::read_to_string(path).unwrap().trim().to_string()
}

#[derive(Clone, Copy, Hash)]
enum Spot {
    Explored(Id),
    Unexplored
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Position {
    x: u16,
    y: u16
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Id(u16);
