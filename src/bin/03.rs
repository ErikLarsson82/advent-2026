use std::collections::HashSet;

fn main() {
    generate_calculate_and_print_forest("puzzle-examples/03-ex1.txt");
    generate_calculate_and_print_forest("puzzle-examples/03-ex2.txt");
    generate_calculate_and_print_forest("puzzle-examples/03-ex3.txt");
    generate_calculate_and_print_forest("puzzle-examples/03-ex4.txt");
    generate_calculate_and_print_forest("puzzle-examples/03-ex5.txt");
    generate_calculate_and_print_forest("puzzle-examples/03-ex6.txt");
    generate_calculate_and_print_forest("puzzle-examples/03-ex7.txt");
    generate_calculate_and_print_forest("puzzle-examples/03-ex8.txt");
    generate_calculate_and_print_forest("puzzle-examples/03-ex9.txt");
    generate_calculate_and_print_forest("puzzle-examples/03-ex10.txt");

    generate_calculate_and_print_forest("puzzle-inputs/03.txt");
}

fn generate_calculate_and_print_forest(input_str: &str) {

    //println!("Parse path and generate forest hashset {}", input_str);
    let forest = generate_hash_set(parser(input_str).as_str());

    let mut squares_found = 0;

    // let mut row_pairs = 0;

    for current_row in 0..forest.dimensions.height {
        //println!("Parsing row {}", current_row);
        let mut x_vec = vec![];
        for tree in &forest.trees {
            if tree.y == current_row {
                x_vec.push(tree.x);
            }
        }
        //println!("x_vec {:?}", x_vec);
        
        let row_pairs_vector = generate_permutations(&x_vec);
        //println!("row_pairs_vector {:?}", row_pairs_vector);
        
        for pair in row_pairs_vector.iter() {
            
            let one_corner = Tree { x: pair.x, y: current_row + pair.width };
            let another_corner = Tree { x: pair.x_prime, y: current_row + pair.width };
            //println!("Checking pair {:?}         one_corner {:?}       another_corner {:?}", pair, &one_corner, &another_corner);
            if let Some(_) = forest.trees.get(&one_corner) {
                if let Some(_) = forest.trees.get(&another_corner) {
                    //println!("I have found both corners!");
                    squares_found = squares_found + 1;
                }
            }
        }
    }

    forest.print();

    println!("Squares found {}", squares_found);
    
    println!();
    println!();
    
}

fn generate_permutations(input: &Vec<u16>) -> Vec<RowPair> {
    let mut row_pairs = vec![];

    for (i, x) in input.iter().enumerate() {
        let subset = input[i+1..].iter();
        // println!("Iterating i {} subset {:?}", i, subset);
        for x_prime in subset {
            let width = {
                if x > x_prime {
                    x - x_prime
                } else {
                    x_prime - x
                }
            };
            row_pairs.push(RowPair { x: *x, x_prime: *x_prime, width });
        }
    }

    row_pairs
}


/// A pair of trees known to be on the same row, used to then match equivalent on other row to "square up"
#[derive(Debug)]
struct RowPair {
    x: u16,
    x_prime: u16,
    width: u16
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