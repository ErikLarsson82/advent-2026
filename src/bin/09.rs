use std::collections::HashMap;

static _INPUT: &str = r#"
...#..
......
F...F.
L..7..
......
...#..
"#;

static TINY: &str = r#"
..
..
"#;


fn main() {
    solve(&mut parse(TINY));
}

fn solve(mainboard: &mut Mainboard) {
    
    'bigloop: loop {
        print(mainboard.clone());
        println!("big man");
        let mut addition: Option<(Position, Tile)> = None;
        'tinyloop: for (key, tile) in mainboard.0.iter() {
            println!("key={:?} tile={:?}", key, tile);
            if *tile != Tile::DamagedTrace {
                continue 'tinyloop;
            }

            let connectable_tiles = vec![
                Tile::VerticalTrace,
                Tile::HorizontalTrace,
                Tile::CornerShapeF,
                Tile::CornerShape7,
                Tile::CornerShapeL,
                Tile::CornerShapeJ
            ];

            let mut candidates = vec![];

            for testing_tile in &connectable_tiles {

                match testing_tile.get_connected_positions(&key) {
                    Some((pos_a, pos_b)) => {
                        println!("I am standing on a tile={:?} and im testing what a testing_tile={:?} would be connected to, im connected to pos_a={:?} pos_b={:?}", tile, testing_tile, pos_a, pos_b);

                        let tile_a = mainboard.0.get(&pos_a);
                        let tile_b = mainboard.0.get(&pos_b);

                        println!("I found tile_a={:?}", tile_a);
                        println!("I found tile_b={:?}", tile_b);

                        match (tile_a, tile_b) {
                            (Some(some_tile_a), Some(some_tile_b)) => {
                                let can_connect_a = connectable_tiles.contains(some_tile_a) || *some_tile_a == Tile::DamagedTrace;
                                let can_connect_b = connectable_tiles.contains(some_tile_b) || *some_tile_b == Tile::DamagedTrace;
                                if can_connect_a && can_connect_b {
                                    if can_connect_from(key, &pos_a, &some_tile_a) && can_connect_from(key, &pos_b, &some_tile_b) {
                                        println!("Adding key={:?} as candidate", key);
                                        candidates.push(testing_tile);
                                    }
                                }
                            },
                            (_, _) => {}
                        }
                    },
                    None => {
                        println!("Ignoring tile={:?}", tile);
                    }
                }
            }
            if candidates.len() == 1 {
                println!("There can be only one!");
                addition = Some((*key, *candidates[0]));
                break 'tinyloop;
            } else {
                println!("Several candiates found for key={:?}", key);
            }
            
        }
        if let Some((pos, tile)) = addition {
            println!("Inserting pos={:?} tile={:?}", pos, tile);
            mainboard.0.insert(pos, tile);
            continue 'bigloop;
        }
        break 'bigloop;
    }
    print(mainboard.clone());
}

fn parse(input: &str) -> Mainboard {
    let mut mainboard: Mainboard = Mainboard(HashMap::new());
    for (y, line) in input.trim().lines().enumerate() {
        for (x, char) in line.trim().chars().enumerate() {
            let result = match char {
                '#' => Tile::Obstruction,
                '.' => Tile::DamagedTrace,
                '|' => Tile::VerticalTrace,
                '-' => Tile::HorizontalTrace,
                'F' => Tile::CornerShapeF,
                '7' => Tile::CornerShape7,
                'L' => Tile::CornerShapeL,
                'J' => Tile::CornerShapeJ,
                _ => panic!("Unsupported character found {}", char)
            };
            mainboard.0.insert(Position { x: x as i16, y: y as i16 }, result);
        }
        
    }
    mainboard
}

fn can_connect_from(from_pos: &Position, to_pos: &Position, tile: &Tile) -> bool {
    println!("testing if from_pos={:?} can connect to to_pos={:?} where tile={:?} is", from_pos, to_pos, tile);
    let result = match tile {
        Tile::Obstruction => false,
        Tile::DamagedTrace => true,
        Tile::VerticalTrace => {
            if from_pos.x == to_pos.x && (from_pos.y - 1 == to_pos.y || from_pos.y + 1 == to_pos.y) {
                true
            } else {
                false
            }
        },
        Tile::HorizontalTrace => {
            if from_pos.y == to_pos.y && (from_pos.x - 1 == to_pos.x || from_pos.x + 1 == to_pos.x) {
                true
            } else {
                false
            }
        },
        Tile::CornerShapeF => {
            if (from_pos.x - 1 == to_pos.x && from_pos.y == to_pos.y) || (from_pos.x == to_pos.x && from_pos.y - 1 == to_pos.y) {
                true
            } else {
                false
            }
        },
        Tile::CornerShape7 => {
            if (from_pos.x + 1 == to_pos.x && from_pos.y == to_pos.y) || (from_pos.x == to_pos.x && from_pos.y - 1 == to_pos.y) {
                true
            } else {
                false
            }
        },
        Tile::CornerShapeL => {
            if (from_pos.x - 1 == to_pos.x && from_pos.y == to_pos.y) || (from_pos.x == to_pos.x && from_pos.y + 1 == to_pos.y) {
                true
            } else {
                false
            }
        },
        Tile::CornerShapeJ => {
            if (from_pos.x + 1 == to_pos.x && from_pos.y == to_pos.y) || (from_pos.x == to_pos.x && from_pos.y + 1 == to_pos.y) {
                true
            } else {
                false
            }
        },
    };
    println!("Result={}", result);
    result
} 

fn print(cartesian_coordinate_system: Mainboard) {
    let mut biggest_x = 0;
    for (pos, _) in cartesian_coordinate_system.0.iter() {
        if pos.x > biggest_x {
            biggest_x = pos.x
        }
    }
    for y in 0..biggest_x {
        let mut tmp_line = String::new();
        for x in 0..biggest_x {
            let char = {
                match cartesian_coordinate_system.0.get(&Position { x: x.try_into().unwrap(), y: y.try_into().unwrap() }).unwrap() {
                    Tile::Obstruction => String::from("#"),
                    Tile::DamagedTrace => String::from("."),
                    Tile::VerticalTrace => String::from("|"),
                    Tile::HorizontalTrace => String::from("-"),
                    Tile::CornerShapeF => String::from("F"),
                    Tile::CornerShape7 => String::from("7"),
                    Tile::CornerShapeL => String::from("L"),
                    Tile::CornerShapeJ => String::from("J"),
                }
            };
            tmp_line.push_str(&char);
        }
        println!("{}", tmp_line);
    }
    println!("");    
}

#[derive(Clone)]
struct Mainboard(HashMap<Position, Tile>);

impl Mainboard {
    fn neighbors(&self, pos: &Position) -> Vec<(Direction, Tile)> {
        let mut result = vec![];
        if let Some(pos) = self.0.get(&pos.north()) {
            result.push((Direction::North, *pos));
        }
        if let Some(pos) = self.0.get(&pos.south()) {
            result.push((Direction::South, *pos));
        }
        if let Some(pos) = self.0.get(&pos.east()) {
            result.push((Direction::East, *pos));
        }
        if let Some(pos) = self.0.get(&pos.west()) {
            result.push((Direction::West, *pos));
        }

        result
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum Direction {
    North,
    South,
    East,
    West,
}

impl Direction {
    fn inverse(self) -> Direction {
        match self {
            Direction::North => Direction::South,
            Direction::South => Direction::North,
            Direction::East => Direction::West,
            Direction::West => Direction::East,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Position {
    x: i16,
    y: i16
}

impl Position {
    fn north(&self) -> Position {
        Position { x: self.x, y: self.y - 1 }
    }
    fn south(&self) -> Position {
        Position { x: self.x, y: self.y + 1 }
    }
    fn east(&self) -> Position {
        Position { x: self.x + 1, y: self.y }
    }
    fn west(&self) -> Position {
        Position { x: self.x - 1, y: self.y }
    }
    fn from_direction(&self, direction: Direction) -> Position {
        match direction {
            Direction::North => self.north(),
            Direction::South => self.south(),
            Direction::East => self.east(),
            Direction::West => self.west(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tile {
    Obstruction,
    DamagedTrace,
    VerticalTrace,
    HorizontalTrace,
    CornerShapeF,
    CornerShape7,
    CornerShapeL,
    CornerShapeJ
}

impl Tile {    
    fn get_connected_positions(&self, pos: &Position) -> Option<(Position, Position)> {
        match self {
            Tile::Obstruction => None,
            Tile::DamagedTrace => None,
            Tile::VerticalTrace => Some((pos.north(), pos.south())),
            Tile::HorizontalTrace => Some((pos.east(), pos.west())),
            Tile::CornerShapeF => Some((pos.east(), pos.south())),
            Tile::CornerShape7 => Some((pos.west(), pos.south())),
            Tile::CornerShapeL => Some((pos.north(), pos.east())),
            Tile::CornerShapeJ => Some((pos.north(), pos.west())),
        }
    }
    fn connections(&self) -> Option<(Direction, Direction)> {
        match self {
            Tile::Obstruction => None,
            Tile::DamagedTrace => None,
            Tile::VerticalTrace => Some((Direction::North, Direction::South)),
            Tile::HorizontalTrace => Some((Direction::East, Direction::West)),
            Tile::CornerShapeF => Some((Direction::East, Direction::South)),
            Tile::CornerShape7 => Some((Direction::West, Direction::South)),
            Tile::CornerShapeL => Some((Direction::North, Direction::East)),
            Tile::CornerShapeJ => Some((Direction::North, Direction::West)),
        }
    }
    fn can_connect_to(&self, direction: Direction) -> bool {
        match self {
            Tile::Obstruction => false,
            Tile::DamagedTrace => vec![
                Direction::North,
                Direction::South,
                Direction::West,
                Direction::East
            ].contains(&direction),
            Tile::VerticalTrace => vec![
                Direction::North,
                Direction::South
            ].contains(&direction),
            Tile::HorizontalTrace => vec![
                Direction::West,
                Direction::East
            ].contains(&direction),
            Tile::CornerShapeF => vec![
                Direction::South,
                Direction::East
            ].contains(&direction),
            Tile::CornerShape7 => vec![
                Direction::South,
                Direction::West
            ].contains(&direction),
            Tile::CornerShapeL => vec![
                Direction::North,
                Direction::East
            ].contains(&direction),
            Tile::CornerShapeJ => vec![
                Direction::North,
                Direction::West,
            ].contains(&direction),
        }
    }
}

fn can_i_connect_to_the_inverse(&(direction, tile): &(Direction, Tile)) -> bool {
    tile.can_connect_to(direction.inverse())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn some_corner_stuff() {
        assert_eq!(
            can_connect_from(&Position { x: 0, y: 0 }, &Position { x: 1, y: 0 }, &Tile::CornerShape7), true
        );
        assert_eq!(
            can_connect_from(&Position { x: 1, y: 0 }, &Position { x: 0, y: 0 }, &Tile::CornerShape7), false
        );
        assert_eq!(
            can_connect_from(&Position { x: 1, y: 0 }, &Position { x: 0, y: 0 }, &Tile::CornerShapeF), true
        );
        assert_eq!(
            can_connect_from(&Position { x: 0, y: 0 }, &Position { x: 1, y: 0 }, &Tile::CornerShapeF), false
        );
    }

    #[test]
    fn new_method() {
        let mainboard = parse(TINY);

        let pos = &Position { x: 0, y: 0 };
        let neigbors = mainboard.neighbors(pos);
        println!("Neigbors of pos={:?} is {:?}", pos, neigbors);

        let filtered: Vec<(Direction, Tile)> = neigbors.iter().copied().filter(can_i_connect_to_the_inverse).collect();
        println!("Filtered on if i can connect {:?}", filtered);
    }

    #[test]
    fn tiles() {
        assert_eq!(Tile::CornerShape7.can_connect_to(Direction::South), true);
        assert_eq!(Tile::CornerShape7.can_connect_to(Direction::North), false);
        assert_eq!(Tile::CornerShape7.can_connect_to(Direction::East), false);
        assert_eq!(Tile::CornerShape7.can_connect_to(Direction::West), true);
    }
}