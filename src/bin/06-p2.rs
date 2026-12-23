use std::collections::{HashMap, HashSet};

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
    let light_grid: HashMap<u32, Vec<u32>> = parse_connections();

    let mut cartesian_coordinate_system: HashMap<Position, Id> = HashMap::new();
    let mut placed: HashSet<Id> = HashSet::new();

    /*
    In the above example, if you were to instead place the light
    with ID 1 at 11,20, place the light with ID 2 at 10,22,
    and place the light with ID 3 at 12,20, then the ligh
    with ID 7 would end up at coordinates 12,22.
    */
    //cartesian_coordinate_system.insert(Position { x: 11, y: 20 }, Id(1));
    //cartesian_coordinate_system.insert(Position { x: 10, y: 22 }, Id(2));
    //cartesian_coordinate_system.insert(Position { x: 12, y: 20 }, Id(2));

    for x in 0..3 {
        for y in 0..3 {
            cartesian_coordinate_system.insert(Position { x, y }, Id(0));
        }
    }

    let edge = 3;
    let mut last_placed: (u32, u32) = (0, 0);
    for y in 0..edge {
        'x: for x in 0..edge {
            println!("");
            println!("Parsing x={} y={}", x, y);
            println!("last_placed {:?}", last_placed);
            let last_placed_id = *cartesian_coordinate_system.clone().get(&Position { x: last_placed.0, y: last_placed.1 }).unwrap();
            println!("Last placed id is {:?}", last_placed_id);
            if x == 0 && y == 0 {
                for corner in light_grid.iter().filter(|(_,value)|value.len()==2).take(1) {
                    println!("Placing first bootstrap corner");
                    last_placed = (x, y);
                    cartesian_coordinate_system.insert(Position { x, y }, Id(*corner.0));
                    placed.insert(Id(*corner.0));
                }
                continue 'x;
            }
            if y == 0 || y == edge-1 || x == 0 || x == edge-1 {
                // Find an edge slot
                for piece in light_grid.iter().filter(|(_,value)|value.iter().any(|val|*val==last_placed_id.0)) {
                    if let Some(_) = placed.get(&Id(*piece.0)) {
                        println!("I skip {} because its placed already", *piece.0);
                        continue;
                    }
                    if piece.1.len() == 4 {
                        println!("I skip {} because its too frikkin large man", *piece.0);
                        continue;
                    }
                    println!("Placing edge piece in x={} y={} piece={:?}", x, y, piece); 
                    last_placed = (x, y);
                    cartesian_coordinate_system.insert(Position { x, y }, Id(*piece.0));
                    placed.insert(Id(*piece.0));
                    continue 'x;
                }
                
            } else {
                // Find a smack dabble
                for piece in light_grid.iter().filter(|(_,value)|value.iter().any(|val|*val==last_placed_id.0)) {
                    if let Some(_) = placed.get(&Id(*piece.0)) {
                        println!("I skip {} because its placed already", *piece.0);
                        continue;
                    }
                    if piece.1.len() != 4 {
                        println!("I skip {} because its tiny tiny tiny", *piece.0);
                        continue;
                    }
                    println!("Placing smack dabble piece in x={} y={} piece={:?}", x, y, piece); 
                    last_placed = (x, y);
                    cartesian_coordinate_system.insert(Position { x, y }, Id(*piece.0));
                    placed.insert(Id(*piece.0));
                    continue 'x;
                }
            }
            

            // .filter(|(_,value)|value.iter().any(|val|*val==last_placed_id.0))
            /*
            for corner in light_grid.iter().filter(|(_,value)|value.len()==2) {
                println!("Placing corner in x={} y={} piece={:?}", x, y, corner); 
                last_placed = (x, y);
                cartesian_coordinate_system.insert(Position { x, y }, Id(*corner.0));    
            }*/
        }
        last_placed = (0, 0);
    }

    
    for y in 0..3 {
        let mut tmp_line = String::new();
        for x in 0..3 {
            let id = cartesian_coordinate_system.get(&Position { x, y }).unwrap().0;
            tmp_line.push_str(&id.to_string());
        }
        println!("{}", tmp_line);
    }
}

fn _styltiga_gatan(light_grid: HashMap<u32, Vec<u32>>, cartesian_coordinate_system: &mut HashMap<Position, Id>) {
    
    let mut corner_id = 0;

    // Find first corner
    for corner in light_grid.iter().filter(|(_,value)|value.len()==2).take(1) {
        corner_id = *corner.0;
        cartesian_coordinate_system.insert(Position { x:0, y:0 }, Id(*corner.0));    
    }

    // Find an edge slot
    for piece in light_grid.iter().filter(|(_,value)|value.iter().any(|val|*val==corner_id)) {
        println!("Piece {:?}", piece);
        cartesian_coordinate_system.insert(Position { x:1, y:0 }, Id(*piece.0));
    }

}

#[derive(Eq, PartialEq, Hash, Clone, Copy)]
struct Position {
    x: u32,
    y: u32
}

#[derive(Eq, PartialEq, Clone, Copy, Hash, Debug)]
struct Id(u32);

fn parse_connections() -> HashMap<u32, Vec<u32>> {
    let mut hash_map: HashMap<u32, Vec<u32>> = HashMap::new();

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
            
            mutate(from, to);
            mutate(to, from);  
        }
    }

    for entry in hash_map.clone().into_iter() {
        println!("Entry: {:?}", entry);
    }

    hash_map
}
