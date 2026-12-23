use std::collections::HashMap;

use Location::*;

static CONNECTIONS: &str = r#"
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"#;

fn main() {
    let light_grid: HashMap<Id, Vec<Id>> = parse_connections();
    let mut cartesian_coordinate_system: HashMap<Position, Location> = HashMap::new();

    let width = 3;
    let height = 4;

    for x in 0..width {
        for y in 0..height {
            cartesian_coordinate_system.insert(Position { x, y }, Unexplored);
        }
    }
    print(cartesian_coordinate_system.clone());

    for i in 0..3 {

        if i == 0 {
            // Boostrap - sort the light grid entries by most connections
            let mut connections: Vec<(usize, Id)> = vec![];
            for light in light_grid.clone() {
                connections.push((light.1.len(), light.0));
            }
            connections.sort_by(|a,b| b.0.cmp(&a.0));
            println!("connections {:?}", connections);
            let (head, _) = connections.split_at(1);
            println!("highest ranking - im inserting {:?}", head);
            cartesian_coordinate_system.insert(Position { x: 1, y: 1 }, Explored(head[0].1));

            print(cartesian_coordinate_system.clone());
            continue;
        }

        let mut candidates: Vec<(u8, Position)> = vec![];
        for candidate in cartesian_coordinate_system.clone() {
            println!("Look at neighbors of {:?} as candidate", candidate.0);
            if let Location::Explored(_) = candidate.1 {
                println!("Skipped");
                continue;
            }
            let mut amount_unexplored = 0;
            if candidate.0.y > 0 {
                let value = cartesian_coordinate_system.get(&Position { x: candidate.0.x, y: candidate.0.y-1 }).unwrap_or_else(|| &Location::OutOfBounds);
                if let Unexplored = value {
                    amount_unexplored += 1;
                }
                println!("north {:?}", value);
            }
            if candidate.0.y < height {
                let value = cartesian_coordinate_system.get(&Position { x: candidate.0.x, y: candidate.0.y+1 }).unwrap_or_else(|| &Location::OutOfBounds);
                if let Unexplored = value {
                    amount_unexplored += 1;
                }
                println!("south {:?}", value);
            }
            if candidate.0.x > 0 {
                let value = cartesian_coordinate_system.get(&Position { x: candidate.0.x-1, y: candidate.0.y }).unwrap_or_else(|| &Location::OutOfBounds);
                if let Unexplored = value {
                    amount_unexplored += 1;
                }
                
                println!("west {:?}", value);            
            }
            if candidate.0.x < width {
                let value = cartesian_coordinate_system.get(&Position { x: candidate.0.x+1, y: candidate.0.y }).unwrap_or_else(|| &Location::OutOfBounds);
                if let Unexplored = value {
                    amount_unexplored += 1;
                }
                
                println!("east {:?}", value);
            }
            candidates.push((amount_unexplored, candidate.0));
        }
        candidates.sort_by(|a,b|b.0.cmp(&a.0));
        println!("all candidates {:?}", candidates);
        
        let (head, _) = candidates.split_at(1);
            // TODO
            /*println!("highest ranking candidate - im inserting {:?}", head);
            cartesian_coordinate_system.insert(Position { x: 1, y: 1 }, Explored(head[0].1));

            print(cartesian_coordinate_system.clone());
            continue;*/
    }

}

fn print(cartesian_coordinate_system: HashMap<Position, Location>) {
    for y in 0..3 {
        let mut tmp_line = String::new();
        for x in 0..3 {
            let location = *cartesian_coordinate_system.get(&Position { x, y }).unwrap();

            match location {
                Explored(id) => {
                    tmp_line.push_str(&id.0.to_string());
                },
                Unexplored => {
                    tmp_line.push_str(&String::from("-").to_string());
                },
                OutOfBounds => {
                    panic!("I should not be out of bounds - something is wrong with the dimensions");
                }
            }
        }
        println!("{}", tmp_line);
    }
    println!("");    
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Position {
    x: u32,
    y: u32
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Id(u32);

#[derive(Clone, Copy, Debug)]
enum Location {
    Explored(Id),
    Unexplored,
    OutOfBounds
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

    for connection_str in CONNECTIONS.trim().lines().into_iter() {
        let (from_str, to_csv) = connection_str.trim().split_once("-").expect("Expecting only one dash (-)");
        
        for to_str in to_csv.trim().split(",") {
            let from = from_str.parse::<u32>().expect("Must be u32");
            let to = to_str.parse::<u32>().expect("Must be u32");
            
            mutate(Id(from), Id(to));
            mutate(Id(to), Id(from));  
        }
    }

    for entry in hash_map.clone().into_iter() {
        println!("Entry: {:?}", entry);
    }

    hash_map
}