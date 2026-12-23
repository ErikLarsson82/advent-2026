use std::collections::HashMap;
use advent_2026::transformer::{transform_matrix_flip_horizontal, transform_matrix_flip_vertical, transform_matrix_rotation};

/*
    This actually rotates and flips a 3x3 grid
    - Next is to try a 4x4
*/

fn main() {
    three_by_three_experiment();

    //_four_by_four_experiment();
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

    print(cartesian_coordinate_system.clone());

    for _ in 0..3 {
        for (id, position) in cartesian_coordinate_system.clone() {
            let (x, y) = transform_matrix_rotation((position.x as u16, position.y as u16), width);
            cartesian_coordinate_system.insert(id, Position { x, y });
        }

        print(cartesian_coordinate_system.clone());
    }

    for (id, position) in cartesian_coordinate_system.clone() {
        let (x, y) = transform_matrix_flip_vertical((position.x as u16, position.y as u16), width);
        cartesian_coordinate_system.insert(id, Position { x, y });
    }
    
    print(cartesian_coordinate_system.clone());

    for (id, position) in cartesian_coordinate_system.clone() {
        let (x, y) = transform_matrix_flip_horizontal((position.x as u16, position.y as u16), width);
        cartesian_coordinate_system.insert(id, Position { x, y });
    }

    print(cartesian_coordinate_system.clone());
}

fn three_by_three_experiment() {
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

    print(cartesian_coordinate_system.clone());
    
    for _ in 0..5 {
        for (id, position) in cartesian_coordinate_system.clone() {
            let (x, y) = transform_matrix_rotation((position.x as u16, position.y as u16), 3);
            cartesian_coordinate_system.insert(id, Position { x, y });
        }
        println!("After cw rotation");
        print(cartesian_coordinate_system.clone());
        check_solution(cartesian_coordinate_system.clone());

        // switch
        for (id, position) in cartesian_coordinate_system.clone() {
            let (x, y) = transform_matrix_flip_vertical((position.x as u16, position.y as u16), 3);
            cartesian_coordinate_system.insert(id, Position { x, y });
        }
        println!("After vertical flip");
        print(cartesian_coordinate_system.clone());
        check_solution(cartesian_coordinate_system.clone());

        for (id, position) in cartesian_coordinate_system.clone() {
            let (x, y) = transform_matrix_flip_vertical((position.x as u16, position.y as u16), 3);
            cartesian_coordinate_system.insert(id, Position { x, y });
        }
        // switch back

        // switch
        for (id, position) in cartesian_coordinate_system.clone() {
            let (x, y) = transform_matrix_flip_horizontal((position.x as u16, position.y as u16), 3);
            cartesian_coordinate_system.insert(id, Position { x, y });
        }

        println!("After horizontal flip");
        print(cartesian_coordinate_system.clone());
        check_solution(cartesian_coordinate_system.clone());
        
        for (id, position) in cartesian_coordinate_system.clone() {
            let (x, y) = transform_matrix_flip_horizontal((position.x as u16, position.y as u16), 3);
            cartesian_coordinate_system.insert(id, Position { x, y });
        }
        // switch back
    }

    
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
    
    let diff_x = 11 - cartesian_coordinate_system.get(&Id(1)).expect("It must be here").x;
    let diff_y = 20 - cartesian_coordinate_system.get(&Id(1)).expect("It must be here").y;

    println!("I must move the whole diff_x={} and diff_y={} to align id 1", diff_x, diff_y);
        
    let relevant = vec![Id(1), Id(2), Id(3), Id(7)];

    relevant.iter().for_each(|id| {
        let old_x = cartesian_coordinate_system.get(id).expect("It must be here").x;
        let old_y = cartesian_coordinate_system.get(id).expect("It must be here").y;
        let sum_x = old_x + diff_x;
        let sum_y = old_y + diff_y;
        println!("I have moved id={:?} to sum_x={} sum_y={}", id, sum_x, sum_y);

        if *id == Id(2) && sum_x == 10 && sum_y == 22 {
            println!("------------------------------ this one right here officer");
        }
    });
}

fn print(cartesian_coordinate_system: HashMap<Id, Position>) {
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


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Position {
    x: u16,
    y: u16
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Id(u16);
