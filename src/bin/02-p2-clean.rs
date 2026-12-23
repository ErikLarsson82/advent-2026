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
        assert_eq!(Red.distance(Orange), 1);
        assert_eq!(Red.distance(Yellow), 2);
        assert_eq!(Red.distance(Red), 6);
    }

    #[test]
    fn waypoints_from_orange() {
        assert_eq!(Orange.distance(Yellow), 1);
        assert_eq!(Orange.distance(Violet), 4);
        assert_eq!(Orange.distance(Red), 5);
        assert_eq!(Orange.distance(Orange), 6);
    }
}