use std::collections::HashMap;

fn main() {
    let id_numbers = parser();

    println!("id_numbers {:?}", id_numbers);

    let mut hash_map: HashMap<u32, u8> = HashMap::new();

    for id_number in id_numbers {
        hash_map.entry(id_number).and_modify(|amount| *amount += 1).or_insert(1);
    }

    let mut scorecard: Vec<(u32, u8)> = Vec::new();
 
    for (id_number, amount) in hash_map {
        scorecard.push((id_number, amount));
    }

    scorecard.sort_by(|a,b| a.1.cmp(&b.1));

    println!("full scorecard {:?}", scorecard);

    let top_three_scorecard = &scorecard[scorecard.len()-3..];

    println!("top three scorecard {:?}", top_three_scorecard);

    let mut total_score: u32 = 0;

    for (id, _) in top_three_scorecard {
        if total_score == 0 {
            total_score = *id;
        } else {
            total_score = total_score * *id;
        }
    }

    println!("IDs for gizmos, contraptions, and apparatuses multiplied together is {}", total_score);
}

fn parser() -> Vec<u32> {
    let input = std::fs::read_to_string("puzzle-input.txt").unwrap();
    
    let mut id_numbers = Vec::new();
    
    for line in input.lines() {
        id_numbers.push(line.trim().parse().unwrap());
    }

    return id_numbers
}
