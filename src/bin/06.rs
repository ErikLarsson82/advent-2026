use std::collections::HashMap;

use advent_2026::djikstra::djikstra_traverse;

static _CONNECTIONS: &str = r#"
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

    for (index, node) in light_grid.iter().enumerate() {
        println!("Testing if node id={} index={}", node.0, index);
        let mut results = vec![];

        for corner in light_grid.iter().filter(|(_,value)|value.len()==2) {
            results.push(
                djikstra_traverse(light_grid.clone(), *node.0, *corner.0)
            );
        }
        
        if results.iter().all(|x| *x == results[0]) {
            println!("Distance to all corners is the same for node id={}: {:?}", node.0, results);
        }        
    }
}

fn _corner_pathfinder(light_grid: HashMap<u32, Vec<u32>>) {
    for corner_a in light_grid.iter().filter(|(_,value)|value.len()==2).take(1) {
        println!("im a corner id={}", corner_a.0);

        for corner_b in light_grid.iter().filter(|(_,value)|value.len()==2) {
            if corner_a.0 == corner_b.0 {
                continue;
            }
            
            println!("run this pathfinding algorithm: {} {}", corner_a.0, corner_b.0);
            if let Some(steps_traveled) = djikstra_traverse(light_grid.clone(), *corner_a.0, *corner_b.0) {
                println!("I traveled these amount of steps: {}", steps_traveled);
            } else {
                println!("Cannot find path to taget");
            }
            
            println!("");
            println!("");
        }
    }    
}

fn parser(path: &str) -> String {
    std::fs::read_to_string(path).unwrap().trim().to_string()
}

fn parse_connections() -> HashMap<u32, Vec<u32>> {
    let mut hash_map: HashMap<u32, Vec<u32>> = HashMap::new();

    let mut mutate = |from, to| {
        hash_map.entry(from).and_modify(|v| {
            if !v.iter().any(|i| *i == to) {
                v.push(to)
            }
        }).or_insert(vec![to]);
    };

    for connection_str in parser("puzzle-inputs/06.txt").trim().lines().into_iter() {
        let (from_str, to_csv) = connection_str.trim().split_once("-").expect("Expecting only one dash (-)");
        
        for to_str in to_csv.trim().split(",") {
            let from = from_str.parse::<u32>().expect("Must be u32");
            let to = to_str.parse::<u32>().expect("Must be u32");
            
            mutate(from, to);
            mutate(to, from);  
        }
    }

    let mut count = 0;
    for entry in hash_map.clone().into_iter() {
        count += 1;
        println!("Entry: {:?}", entry);
    }
    println!("Total nodes {}", count);


    hash_map
}
