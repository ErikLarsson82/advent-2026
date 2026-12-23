use std::collections::HashSet;

fn main() {
    // i moved all
    generate_calculate_and_print_forest("puzzle-examples/03/03-ex1.txt");
    generate_calculate_and_print_forest("puzzle-examples/03/03-ex11.txt");
    generate_calculate_and_print_forest("puzzle-examples/03/03-ex12.txt");
    generate_calculate_and_print_forest("puzzle-examples/03/03-ex13.txt");
    generate_calculate_and_print_forest("puzzle-examples/03/03-ex14.txt");
    generate_calculate_and_print_forest("puzzle-examples/03/03-ex15.txt");
    generate_calculate_and_print_forest("puzzle-examples/03/03-ex16.txt");
    generate_calculate_and_print_forest("puzzle-examples/03/03-ex17.txt");

    generate_calculate_and_print_forest("puzzle-inputs/03.txt");
}

fn generate_calculate_and_print_forest(input_str: &str) {

    println!("Parse path and generate forest hashset {}", input_str);
    let forest = generate_hash_set(parser(input_str).as_str());

    let mut rotated_squares_found = 0;

    for tree in forest.trees.iter() {
        for tree_prime in forest.trees.iter() {
            if tree.x == tree_prime.x && tree.y == tree_prime.y {
                continue
            }
            // println!("tree {:?}    tree_prime {:?}", tree, tree_prime);

            let (location, location_prime) = square_up_my_dude(&tree, &tree_prime);
            // Make a rotated square of these two points and check the two other points

            if location.y < 0 || location.x < 0 || location_prime.x < 0 || location_prime.y < 0 {
                // out of bounds
                continue
            }
            if let Some(_en) = forest.trees.get(&Tree { x: location.x as u16, y: location.y as u16}) {
                if let Some(_och_en_annan) = forest.trees.get(&Tree { x: location_prime.x as u16, y: location_prime.y as u16}) {
                    // println!("EEEEEEN OCH EN ANNAN VETU {:?} {:?}", tree, tree_prime);
                    rotated_squares_found = rotated_squares_found + 1;
                }
            }
        }    
    }

    forest.print();

    println!("Rotated squares found {}", rotated_squares_found / 4);
    
    println!();
    println!();
    
}

#[derive(Debug, Eq, Hash, PartialEq)]
struct Tree {
    x: u16,
    y: u16
}

struct ForestSize {
    width: u16,
    height: u16
}

struct Forest {
    trees: HashSet<Tree>,
    dimensions: ForestSize
}

impl Forest {
    fn print(&self) {
        for y in 0..self.dimensions.height {
            for x in 0..self.dimensions.width {
                print!("{}", {
                    if let Some(_) = self.trees.get(&Tree { x, y }) {
                        "#"
                    } else {
                        "."
                    }
                });
            }
            println!();
        }
    }
}

#[derive(PartialEq, Debug)]
struct Location {
    x: i16,
    y: i16
}


fn parser(path: &str) -> String {
    std::fs::read_to_string(path).unwrap().trim().to_string()
}

fn generate_hash_set(input_str: &str) -> Forest {
    let mut hash_set: HashSet<Tree> = HashSet::new();
    let mut forest_size = ForestSize { width: 0, height: 0 };

    forest_size.height = input_str.lines().count() as u16;

    for (y, line) in input_str.lines().enumerate() {
        forest_size.width = line.chars().count() as u16;
        for (x, char) in line.chars().enumerate().into_iter() {
            if char == '#' {
                hash_set.insert(Tree { x: x as u16, y: y as u16 });
            }
        }
    }

    Forest { trees: hash_set, dimensions: forest_size}
}

/// Using two points and assuming a square (possibly rotated) find the remaining two
fn square_up_my_dude(tree: &Tree, tree_prime: &Tree) -> (Location, Location) {
    let x1: i16 = tree.x.cast_signed();
    let y1: i16 = tree.y.cast_signed();
    
    let x2: i16 = tree_prime.x.cast_signed();
    let y2: i16 = tree_prime.y.cast_signed();

    let diff1 = x2 - x1;
    let diff2 = y2 - y1;

    let return_location = Location { x: x1 - diff2, y: y2 + diff1 - diff2 };
    let return_location_prime = Location { x: x2 - diff2, y: y2 + diff1 };

    // println!("{} {} {} {} diff {} {}", x1, x2, y1, y2, diff1, diff2);
    (return_location, return_location_prime)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cornerfinder() {
        // aligned square  { x: 0, y: 0 } { x: 4, y: 0 } { x: 0, y: 4 } { x: 4, y: 4 }
        assert_eq!(square_up_my_dude(&Tree { x: 0, y: 0 }, &Tree { x: 4, y: 0 }), (Location { x: 0, y: 4 }, Location { x: 4, y: 4 }));
        assert_eq!(square_up_my_dude(&Tree { x: 4, y: 0 }, &Tree { x: 0, y: 0 }), (Location { x: 4, y: -4 }, Location { x: 0, y: -4 }));
        //assert_eq!(square_up_my_dude(Tree { x: 4, y: 4 }, Tree { x: 0, y: 4 }), (Location { x: 4, y: 0 }, Location { x: 0, y: 0 }));
        
        // rotated square  { x: 1, y: 0 } { x: 4, y: 1 } { x: 0, y: 3 } { x: 3, y: 4 }
        assert_eq!(square_up_my_dude(&Tree { x: 1, y: 0 }, &Tree { x: 4, y: 1 }), (Location { x: 0, y: 3 }, Location { x: 3, y: 4 }));
        assert_eq!(square_up_my_dude(&Tree { x: 3, y: 4 }, &Tree { x: 0, y: 3 }), (Location { x: 4, y: 1 }, Location { x: 1, y: 0 }));
    }
}
