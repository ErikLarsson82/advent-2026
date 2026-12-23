use std::collections::HashMap;

static INPUT: &str = r#"
...#..
......
F...F.
L..7..
......
...#..
"#;

static BIGGER: &str = r#"
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"#;

static _INPUT_FILLED: &str = r#"
F.7#F7
L.....
F..JF.
L..7..
F.....
L.J#LJ
"#;

static _TINY: &str = r#"
...
...
###
"#;

static TINY_SOLVED: &str = r#"
F-7
|#|
L-J
"#;


static HERRE_MIN_JE_BIG_MOMA: &str = r#"
#......#...........--.........#....F.......#.....#.......F.F.........F........F.....F..7.......#..#....#...7......7..#..#.....-...-...-.#...
...--.......J.L-...-.|.|.7..-...|.|..7F7.J...F......J|.||...|.-.-.-7..|..L--7....J....|...L.7.....7.|.L...7....FJ|L.L..L...-.-..-..F.L......
......F-..7.7.#..-.........F.#.....F......J.7.#.F.|....||.....F..-..-..J...FJ|.J....|..L.|.-..#.F-..|...#...|...-....J..||...#F7.......7L.|.
#LJ..-...#.J..7....|.-..--.......|....-7....|....#...-...JL.F..|L.|F-....-....L..|.|..|....-7.........L......F.7....F...L.........-.|.#..|..
...-..-.|....7..--J..-J|..#.|.|...|.|....F....-....L..#L...-JF..7..J...|....JL.#....J.JL....JL....J..L...7|||.#.......J..F..FJ|.-.-..|.-J..|
L....L.7..F.#L-....F-...J..J.J.......7..|..7.J..|...-.....L.......-......L.......|.7....-.L-........#..........7.7..-..J.....-.L...7........
.-.J..#.|..##....#...-...J..F....L7L..|.....F7.7.|...7|.L......L7.-.F.LJ...J.7#L..#..F7#....#|....7F...#..|L7.J..|.L..F.L.-......J..|..--.L7
.......J..L.....#..#..7.-.#........F.|.|.|.7..-.|...|...7#.L.......|..-.7F.F....J..|...F.|.L..LJ.J...|...L.....L....7.J.....|F--.#|L.|.F....
F.-..-J..-.|L.......-.....FJ.J..-J..7..........F..|..|.F.......|#.J.-..7.....7||....7.......-......|..|.7.........-.....--.L....J.....L.L..|
........F....J..L7.L...7||..F..L...#.-7..F..L...#|..F...#|.J#.....--....#.J.F...|.7#..7#.L...|L..L..-..#..|F....|L..F..#....#FJL.JF..-.#.-J.
#L.L.F.|...-....F..7......F...F7.L7.-.......F.J........L.....7.7....7.|..L...7L....7.......|...7..F...|.7...-.|L...J.FJ..........-J#.......|
........F.-..-.L.F..F...7..-.......L..-7..|.....7...F.|..-..|.#.7.J..|.JL.|.#...F7....F7.J#...J.FJ...7.|.L.......L-.J..L..JLJ..#....#.7.F...
L...|.7#.-........|...-.....J.J||..#F-......7|.......#....7#...7....#.7.......#..LJ#....J..F.L....JL..||L....F.#|......#.....JF....L...|...|
.J.J..|.-...-..7F..|.-...|.......7L7L..||.F-....L.|...JL......|...J|.7|.F.#.....L..#..L.#.|.7...7L.......F.|...F...--7#..-.|...LJ.7.J..J#..|
L-.....L-.|..--...7.#..7.|F.#|.......|..L...FJL..#...J..-.#L7|..-..LJ.....7..L..--..JF........-...7#|..#..F...|...-..L..-...J.7....J........
...JL.|.....-......L.......L..LJ.-JF...|..-J..7...J.J..F...7..F......---.F.#.-....#...L..J|.7F...-.......|.--...JL.7L.J..#.F.J..F...|...JFJ|
L.....|......-7.--..L..L.|L.-.-.....#||......#...J........||..|.|.7.7..-..F...|F..F.#...7.....#F...|..F.F.#...F.......#..FJ.7..#.|.L..#.....
..F.#.|F-..|F..|.-...J.-...-....J..7...J...|..J.-..L.#.FJF...|....|..L..F.....J.-......7.....J..||...7...F.||..F7.-7.|.....7..L.....7|.....|
.|........L..7..L..7L.#...L..|.........F.F-..L...-7.7......|..J...........-..F....|..L...F.||.....7.....|.....|...7...JF.-JL.|.J|..7|....F..
|...L7...F7.......J...7.7|.7..F..F...7......JF.......L.F.FJ.|....|..F--.|.....----...-.F...J.|..##.........|F-.|.7..--..#...F..7.L....F....7
.||....7#.|...-..#...7.F.....L.L..-...JF.|....7..F....|.7..|...-..F7|....-.-...--...L...L...J..-..7F.....||...#.7.|...7...7..7.....7..|..F..
|...-7...J...L..|...7.|.7..J..-....J.7..#.L.|#.F.......F..J|L....L.......-.......7F-7F.F..L-..F..|.....L7..|...7.|...F.........7..F..F.LJ..J
..F....7L....F.....7...-....F...J.--.J.....F..J..7#.|...#L7...L.F.F-...J..F-...--...........J..LJ.|..-7.....L.J.J..|.J#...|.|...7#L7|.......
|L..JF-..J.|...J..7......|.|..L...-.-..|....F..........JF...J..J.|....F..L...L...#.L...7FJL...L...|.J..|...|.-.-..7....|.....|L-.....J..|..J
L......#L7...-...7..-.--.....L.F.L.7.-..|.FJ.7...7L..7...||.....J..#.|.7F......-..J..7F.L7..J..|.7..7.......L.-....7..J|..|.|...#.-.........
.7F.|..F..L....--..7.7....F.-.|..F.JL.......#.7.J...-.F.|....7.7.-....#..F..J.7..L..#..#...7....#...JFJL.J.|...J..#..#...-...LJL.F..J..-.7..
..|L.L.....LJ.7.-.J.....J.J#......#..|..LJF..7|....L...F.|.F..F...7....F...J.-...7#F.|L..7....|..|....-......-.7.J.7.......-.-..|.--....-..|
.|L....#F...-J....F7F.-...--.F.F7..........FJ.....#..|....JL...F....J....--..-..F...|..|F...|..F.|...#....F...-.#.J..|...JF.7....F....F7.7|.
|..7|.F..L.F..--J.......--..-.L...|F.#|.7.J..||.-.F.........-J...F......#.....||.#.7|....F7L..JL..L.F...L7.F...-.....J.....F..|F7L......||.|
.|..|..|.7...-....||F..7#..#....|...F7...#.-.....#.--....|#...|F..L..|....||.L......|.F-7|...-......||.|..........J|...F..F.FJ....--..J.....
|.J|..|.F..#..F..|..|.JL..L..L.....L..|.F...-7.......#..7...F...#...7|.|L7..L..L7..7...F...#..#F.JL7|.|.|.--.-..|...J.|..|.#.-..J...F..-.F..
.....|...7|....L..|..-...7F-.....7..7|...L-...|.-J|.|.-..FJ|...|.7F...|...F..-....-J..7....F....7....L.|....-.............|.7..L.F.|.7..L..J
.JL...|....L........F.F.....-......#.|.LJ.7.L7.......L..7.#..|F.|..L.|.7F...F.FJF...||.FJ.#...J#.|F.....|.--....7...-.|.#|.|.|....L......#..
#....|..L7L.F.7..||...J|..JL.-.F..-.J.......#L.F.L.||....L.|.....|L..|#...7..|...-7L...|.....|..|.....|F...-.....7..-..L......|..|.-....J.J.
....F.|.#..J.7.....-....F...#...--.--7F.F.........#....L-..|..|........7##..|.#|.....|.||#.7FJ...|..L....--.--..F....7..LJ.-.|..-........J..
..-7.#....L.....J.#..-.|.F..F.L...#......L..J..|...|.|....|..J.F.|..|.|...J.....L...|.....F....|||...|||...-....L..L..F......JF-..L.......J#
.7....|.L7.J.F.-........J....F..JL.L...J|.J..#F...|..J.|||....J.#..L.|...J..|.|#..|#.||....#FJ....L....|#F..--.......J.FJL.-....#|..-.F.F7F.
|....L.L..L.L....F.F.......L.J...7L--J...|.....F....#.....F....L..7......7L.||.....F...7|.L.....J.7.|.|.F.F-.--.L..L--....-...-.......JF....
L.......F....7.-..#|..7...F....7.J...F.L...|.|..|.L..J..||.F....7...-.L.........L.#...#....JF.|F.-.....|.........F......F..7...7.F.7...J.-.J
.-...L....L7|.#..L......F7.--7..L.JF....-.#....#....J....|...||...7#....--J..-JL.....|.J|....7.......7..#F.J#.J.....#.J..L..F.-J..#.F...L.-.
.--.|.J.7...J...F.F.7.7...#...L.....-....L..7.L.L.L7F.#.7.F......F...FJF.-7.-.7....J|.|........#.J..-.F......-...L.-..-......#..7..L........
#.7F.|........F-.......-.|F.|..--....7.....-...L....J###.J.-..|...#L7...-..F.-.L..7....L...#..J...J|.7.7F...-..#..7..7..--..L-....L...F.L7.|
.......F.L..|....J||.......7.F....--..F.L.F...J..7....#.--.-.|.|.L.....F.JL.F7.7..JL.J.FJ...#..L.-..|.#...J...#..#.J#.....7.7........J..F.|.
...7.7.....7|.-........-....L..J....JL.F.#L.-.FJ#.7.7.....F...|.|.-.#.|.7....|..L....-..#.-.....-.J..|.7...-....L.....J....#..|F.F....FJ....
F.....F.-....L.7..-...F.L.-..F..--.-.....-...|...7.|...|....|#.......J.#..L......-..|..L.-..L..7....|.|..7....7...L.L-.J..-..J.....L.....J|.
...|.#.....LJ...|L...F..........-.-.---.F.7...7.7...|...|..L..J.7#.F-...7.......L7.|....-.-...F.|FJ|.........#...-.J.....F.L..LJ.-J........|
F.-.L..L.L...L-...#...7F-.7.7|.-...7#...J#...7.|...F.F.L..J.-J...F....J|....-.|..J..F....7...L.F......-7.F....7...7..#L.L.........-.L.|...L.
.7...-J......--JF..J.F......|.F...#....--.....L..F....F..#......7..F.#....JF....L-.7...||...7...#||.......#L-....J.J#....#.|..F7.......-.-..
#L.F...L...-...-.#....-.|F7|.....-....-...#L.F...J...L....J..|...#..#...7..||.7.......L..7....||.J..-.-..7...|.7..-...F....J#.....|.....F7..
.....7..-..-.-..-.#F7#.-....7#L..--.-..7F...#.FJ..L-..F..J..#...7...7.....L..F.FJ.|L7..-....-..||.J.....J...J...F-...J...J....7L.J|F.|....J#
.-..J.--.......7..F.....F..-...L.....F7...7..J....7...|#L........|...-.-.L.#.....|......F..L..-.....L.L..-...-....7.-....#..||......#..|...#
F.F.--...--.--..L...7.-..F..#||..L-....-....F7.7.....|...L.7..|.J..-....-.L..7.#|......J|...J....-.F...7.--.L..L.-.#..##F.#|L.F-.L7F-7..LJ..
||......7......-...J......7.....L.#..-..7..L........J..7..#....F..|#|..|#..L..J...-......LJL.J..L--J.7#.......L...-.....J.......L...........
....--.||.F.-.-.7....J|.|#....-.....-.--..L-.7F...--.||.....||..L........#..JF......F..J......|..F.-J..-.J..--.-J...|.J|..-.J.7...7|.7..|.J.
L7.7.--....F...7...J.-..|.--......-.....#|..-.|....-.....FJ....|...L.J.-...L.|.7..7#.--..L.-7.....-..F-.-..7..F.#|.-....|..#.7.-.|..F....L..
....|F.#.7..#L.|.#..#....|..-.F.-J..7L....L..-...L..7.7.-........F-.-.7.-J....|.-......-......|.F..7..#..J...L......F7.7......-....-..7.JF.7
....J|.....7..........-..|........L7.7.--..F.7.7.....|...#.7..F7#....7....L.7..#....L-..|L...L...L..-......F....-.......-.F7...J.F...|....7.
#L.....F.F..J.-..-.7|..L..J..-.L.|#....-.#..F.|.....-.....7......||.J.F....-..L..7.#..#...L-..-.-..7..F...7..--...7.|...7......#|.F.L..J|..|
.....-.....-..F--.........F.7..-..--J.F..7..L..-.-..F.......J..FJ....J.|..L.7..J...F.L..FJ...-.#....|L...J.7...7F....#..L...F.#..L....F...F.
L...-..J....L....7F....J...F...........|..#..L.....-.#..7.J...|L.7....|...7F...#..J.7.....L...L...L-......#.......7L..J......L-..7.J#.......
..7..7...F...#F.-..F.J..|.|.....J..FJF..J..|L.-.---...L-.F..|#.....F...F....--..7#..L.#.7...|...7...7L..JL..7|L.-....|......-..-......-.....
..|....FJ......-...........FJ|....7...L...|.....-.....F.#.-..F7F.F..F.|.......|....|.....|.F.#F-..J|......-7|......|..L-.LJL-.-..-..L.......
.J..J|....|.7.-.-.F7.-...||......FJF7.---...|.7..#.7.-..7...-J....FJ...#|.L.F....F......J...F.......LJ..F.....J#F.#.F7.....7...--..-.--..-.7
..L.FJ..L..#...-.L..J......7L-.L....L..-..-.....L.J......||...|.7..##..F...#.....|.-..-..|L..|...---..F....L.#...L......-7#....-.F.........J
F.....#..-..7F-.J......-..#.....-.-...J.7...L..7...LJL..F..J..J#......#.......J.-...-..-...-J.#.7.7....F..#....F..-..L.....|F.F.L....-7F....
.......7#..J...F.JL.LJF..|..7.-....F......#.......J......F..L....7.L....-..7.7.-...F......7....JLJ....#L.-...L........L...J.||.....-........
..|..L..........#.........L......|L.|..--..7F.-.#..L...FJ.....|..J.--..7....-...-....--..|.J..7...-.7.....-...JL-.JL.L.7L.#L......-..J.J#.J#
L...7...L.7....-..|.|.7F......-.L..7.--...F........7F..|.-J..#..F......||......-..F.L.......|...|..-.LJ.L-..7..-....-.-..7.7.-..--.|..-.....
..--.....7....-.L..J.#....7..-.F........7.L.J...7.7.L.....7..7.|.|.|L.J..L..L.-......--..-.....J..|...7.-.-7..L.#F.F.#....||.7.-.......-7...
...7.7..|.....-J....|.--..J.F...#.7F..7F...-...J.-.|...7...L......|..#.7...F.#.7.7......-..F7L..-7.|.|...-..7...-...|..L....-....-.7...-...7
..#.J..L.#|..F...F...J..F....-7|..L..7..##F.-...--...|..F.L.-7|.J.J...J.....|...-.|..#F..-....J.......#....#.|.7..F..|..-.F....-....F...-..J
F....#..F.J.-.L.#..L.....F......|.....F........J......|............|#...#..7|L.-...#..JF..7.L..-J|...-.L-.-.|.#..|.......L.|.|...F.F.L.-....
|F-...J..7..F7....L.JL-.7...|..7..#..L.F.|.J#......|..JL.F.L.#.|F....#|...7...F.--...F..L..J.....|.J..L...-J....J.F7.-.-..7L...J......-.J...
.L..-..J...#|.......F.....J.L-..J...-.7....-..--..L.....#|..-.||.-...7.-..|..JL.--.-..LJ..-.JL-...7....7F.F.L...........#|....F.--J.|..#..|.
|..F.7L.JF....7.7.#..L.#F.....J...L-...7F...F...7F...F-......J..#.....F..J..L.......-..........F...L.-J..L...|F.....7.J.-.F.J..#.--J.J..||..
.|.J#.....#...||....|..-.F.FJ...#.....#......F-7|..7...7......F7...-J..--...---.L.....7.F..J.F...|#.7..F-..-....F..F...-...-.-......--.....#
|....-.|.|.--...#F...|F..J#L...-.J...-.|L-..-....-....|.#.F.....L.-..|#......F.#..-7.-......J.-......JL.....--.|.....L-.....7.7F...L........
.JL.7..|..|..F.|....#L.|.....J..-.|...JL-..-.-..-7.-J......-J..J...F....LJ.J....L..L....7.F......F.-.-....JF..J..#F7..7...J..J....L.F.F.|...
...#....||....L...J#..#.|L7L..--....-J...L..7.......F.L7.-....F7L7..-.7..7...7.J..J..J|.L....-.7.JF.7...7....#..#..|.|..7.-.F.L-.....#.7..-.
.F....|...|.F....F...........F..-.--.7.....|..L.L-...-......7#.....-.-.L.......#...L....F.-...-......J...J....J.7..........#.L......7....-..
..7....|.-...7F..JF-..|.JL.JL.#.-....J#.F..|.-..-...F..7.7.J...|.7..7...J...--..LJ..JL.|....-...-.F...LJ..#F.J.7L-J..-.-....J......-.|.L...#
L.....-...7|#..L.-J.7|.#.7........-7#...|#F......F.|........FJ....J#..|.-.7....|...F..|.#F-....|...F....J...........7...F7.7..L7....-.L-.J..
.JF-.....-J..L.....J......L.---.....7.|......7|...L.F-.L...|.7.7...#F........|L..F..7.......F7F.|.-.#.J...7.JL.L.F.#......J....|L.|..-..-.-.
.....FJ....F......F.F.7....#...-.J.-.....-.......-.7.....-....#.||...L..|LJ....F..F.|.7||.....J#........L......7....F.L.J...J|.....JL....-.7
L...F....-..FJ..#....#L.-.....-...-...L.L.L..#F.L.7....-..J#F.F...|....|...7.F.....|.|||...-.-...FJ..F.7.7LJ.....F.J.L...J...........F.|F...
.....#.--.7|..7|.7.7#..#.J.L-J.-.-.--....L..7......#.J#.-...J..7.|..||#.FJ......L.|.L..|F.L7.7......7.#L...-..-.7L-...J....--..-.L.....J.--.
.7...7...7|.....J........7|..#....-....|..L...F.F.7.......JL....|......J|.J.J........#......J.-.-.|#..F...-........F.....|...-............F.
........||.J..F..-..F..L-..J|..F..--.J...L...-.#.....J...F...|...F..J||...-...7.F.L.L..7.....#..-....#.-.-.7....|.LJ.L..J...7...J.JL.L..J..#
...L-.....#....L.....#.7....||L..L........-.L.-..L-....7L.|.....|.-....L.7...|.....|F.|....-J....-J...7.7...7.J#.......-..7|.....L..........
F...F.L.7...L.-...7.....|...|L-....L...-.|...7..7...J....7.FJ....#..|.|.......7....|.#.-.7..FJ..F.-..J.....-.#..F..|L....J..-.F7..7F........
...L.............F....-.J#........L.-.-....L......-..7.J..|..-..-.J....L...-.F......|.-........7......F.F...F..||||....|.........J...JL.L.-.
L-.-..F7F.F...-.L..-.F--...F.7.7.7......--.....|F..-..L....#F....7......-.L.7..J...7...||F......#....L..J....LJ.....|L..J.-.-.JL..7.7....F.#
..-.-........F.F.7..#...-.7.7.....JLJ..-.-.F.|...L..7#..F7..|...-...J.J..#...|.7F.F....L..F.|F...F.......-..-..F.-.........-.-.....|.||.....
..7F..||.|.L......F...7#.7...LJ.J....|F7..L.#.J.J..|.........|L-..7....7|...|.F.L..7|...-..F..|.|L.|L.--..-..7..-..-J.--.-..-.#.-.#|.J.|....
F-.|..|......-.....#......J.#...-J.J...........#....7.|..|.|....-....L7..L7..|..7.....J...|.-J..|........-..-.|..F..--....7F..-J.J....L..JL.
.......||.|...-.-JF.F.F.F...F..7....7#|..J|FJ......#....-..||.7...-....F.#L...#F...L.F.-...7..J..|F.....F......|..-.........L-....J.J..--..|
#F.L.|...|.F..F-...|.-....J#.......-..........|...-...7..7...J.J#....|#.....|...F..7.|#..F7....||....|.-..-.-.L.L..F.L.7.|.7F.#..-....-....|
....|..L..|L.J...-7.F...L......L..-.#.F..-.7.......J.|..-..L..#..||.F..J.|.|...J.F..J...|..L.....7..7..F.L...7.7F...|......L....-.-.J..F.|..
..J|..-.#.....7.-.....7...L7|.J.....-...-.7|F...-.F...#..#....F.L..J.7L.....L.....7..JL7.JL..JF.-....#F.L..-.J...|.|.....F..--J......JL.L.L.
.|..|....#.....J...-7|...F.....J..L..--.......|...........|.F-.F....F..J.J|....||..L7..L...JL.|#..J....F-..-......L.L.7F.....--..--.7..#....
|....#.........F.LJ....7...7|.-.-...-....J#.JL..|..-.7.L.|.|..-..-...7|.....|.7.........|.#....7.-..|L-...-..L..--....L..-.F-.7......|......
.J|...#.-7...J..#.7...#.JL.....#..-..-.....#...J..F..........#.7..-.7..|#L.|.J.7#.J..|F.|L.L....#......#......|...-.7.-......7..F.F.#.F...L.
....||.7#...7.J|...-.#.7.....J..J..7..L..7.F.F...J...7.|..|......J....J|..#.....-J..J..#..J..||F..L...J.7FJ|.J..F7.7.....L..F.|.J.J....-...J
.|....|...-...-..........|....7..|#.....7...7|F7..7.7|...F..7.7...JL....|..F.7.7...F..|.J.......|......J.....7...||.#L.F7....#.....F.-...L-.
|..LJL..-......--J..F.F.7..-.-..|..--.J..F.#.....7....|...7..#..J......J..J...#...J.|..L..J.||...F.|.L-.|L....JF......#.....-.---...........
L....F7|.-.||.-....L...#L.....7..|......|...|..L.|.||..|L......L..7..L..|..F....L....|......|...F......J..7....J....-..JL..-.-....L-.J|.|L7#
..-...|...L.L..--.-.-.7....FJ..|....J|.J.J......J....JL...|..L7..|..F.......#|.....7...J.J.........L7.L.....-....L.7........-.|.............
.....|..F..7..F......7....-......|.7..F....F.L.L..|....#.7...7.|..|.....F....J.-J.F..|......|..LJL.....|.|.....L7...J.7|F...-J.F7F-.7|.J..F.
F.|...F........F-.-.|....F.7.7L.L.#..#|F.F..--......7F..7..F....J#L.F--...J|.7....J#|....J||......J.#.....|||.F...............L...-...F....#
.-..-.|..-.7.7.JF....#L...#....#....L....|.7...L7.|||..|.-..F....#......F...#...L.....7.|....-.L...J....F....|..F...|......-.J...-.L...L..7#
F....#..7.....J...|..F..J.......JLJ..J.J..F.|..7.....F.......|F...J.#.J...J|..|L-.JL...|.L......7.--J..F...|..#..7...7L...7.-...F.L.J.7.J...
.--.L.-..J.-.F..F.....-....F..7L...L.....J.....L7..||..---..||.L.7...7.J|....7......|.#.L.L..JL.....F.#...|..F....-.7....-.|.J||.L.-...L.|FJ
........-.-...|.|...-..-.-.....#..|..--...-.|#|......|...7F...L.#..FJ....#.|..F7.--....J..........-.|#......L.L7...F.|......L.......-J|FJ...
L7.-J....F........#..F..7..|..|F.-.......7.....L.7|.||#.....|.F..-..F7...7......L....7.....7.7.L...7...|..#..F......#.F....7.-.--..-..|...7|
..F...F..J#.J.7..#..............F....J.J..|L.|..-..|...--.|..L.FJF.F.|.....|L.#..F7.-.#..|..F...JF...F-....F..----.-.L...7....-.......J.J...
|....FJ....#...JL..L.--.7.J...7.J#....L.......|..F..LJL..7|.|.....|.#..7FJ....##......##...7.#.J.......7.7|.........J.7.7..F.|.J..|.L..J.JF.
...L...F.|L......-.....7.....F.F...F...J#.|..|.-.............L-...||.......-J...--.F7.7.....|.-..F-...F.#..L.|.#|....J....-....-.L......J..#
.FJ..#..#..|F..J|.J.7.J|..-...-..JF.#.|F...F.L..##.F.7.-.7F.|.......L..|F.-.-.|........J|L...L7.7.F......F.......--.F.F..F..-.F...7.J....L-.
|.FJL..L......7....F.#..F.F7.-....|F...|F...7...7...#..--...|.7F.#..FJ..L....|.#|..L.......|.-.....7|.F.L.|.-7.J#.-..|.7|..L..L7.....F....-.
.....F..7..F...J..J.........|...-...L.F..|.#|....L...|...#...#..#.....||...-..L..J....L-..FJL.F.|.F........#..L......|F..J.F.|....|||..||..7
F..J..|.|.7..F.F...-J..|......LJ...7..........7#....J..7....J.J.7...#..|....7..J..JL....|.J....#.J.7|.||.|.....J|..L...-7F..7.J.7F...|..|...
.|..F.....|F....F.F......L.F.|....|.J.7#FJ.|.-........|.7||..J...F.|.--.F......F.F7...JL...JF7......|...|...L.F...F..JF...........7.L..|..-7
|.....-JL..J#.-..#..--.|L...#...|...............7|.||F.#....L.|.|...L....F7..|..F.......7......7.7.|.#FJ.|...#..7...-.....7|.-.-.F......|...
...F.L......#F..|..|.......|..FJ.L.L.7.J.J#..FJF........7..L.|....7F...|L...7..|..L....-..J.#.....J.|...J.F7L.L..J..-.F-7...L.-...-.L....|.J
F.|.L.J...7.-..L.......|.F..|.........-.L..#LJ...J.J........|..F-..JL.-..-7.....F....--....|..-J.-.L.........L-....-.F....7..-.F...#..L...-.
|..L...-......L.F..|#........-.....7...J...-...F....J.7.J.....#.-............F-.....F-.-.#...-...-...-.F.|........F...#..7...7..#....F7.|...
..-.-J..-...#L..J......J..LJ#...-...J....|F.|...#.-..7...L.7F..-.J.L.LJ.FJ.......|......###F....L.7.-...#.-..J.|.7...-.|..JL.J|...7F.....|.|
.|....--.J.#..L..-7|L7...#..F....J.-....||....-..7.J||F.L.F..#L.-..F--.J....7|..|....F7..#..L..J..J#...L.....7..7...7....-.....FJ...-.|.|.|.
...-.-..-.|F...-.....|F.J....F.#L...|..|..|..F....|....|.J..|..-.-....-.|..-.....|L...|F.....7..|#....J.-.-....#.F...|..F.F7.JLJ#....J...|.|
F......L.|..7F....J.J..#....7.#...|..F...|.#....7#.|#........|...7..|#........L....7....#...7.||....7......#.7..J.7.J..7......-..||.L..|.||.
...7..L...JF...J...L..-7.....|..L.....-...L.L..7.....|L-7...-...-..|...FJ.F..L.|L.7L.#.L.#|..L...|F......J....|......J#...|..7.7|...7...|..|
F.-.|..#....-J#.J.|.7..|#L.L..L7.7.LJ#..|..L7..|.J..J.........J.....F.|..L.......#L.L..........J....|....F--.L.#|..-........J....7.-..-...|.
.--7.J...........J....|.F-...|........|..#.......F.L.|....J|.|..--...#....#L.|..........J..F-.|.......|.......F.JF...-.||LJ..|||F..7...JF..|
#.7.-.F.7....L-....L.7.....JF....|F.FJ|.F-.J.||.J..F...|......L-.7......-J..#...F..FJ....-....|.-.||......F-..|.......#......J.|.7F..F....||
.......#.-.7.-.7..F.7L..-.F..#.L............J....7..F.|...L..7..#..|.7....J.7|...L...L7.7..-...7.....7|.|..7..||.L.-...F.L.-....7..7..L.....
..F.......-...7..F.#...L........J||....-.JL..7#L..J......-........-...7....F...|..F7|...J....L.....|........|...L.F..-..|....L.#..#.F.....J.
#L.L.LJ.F....F.F..7.J|..-.|..|....L-..|.....F...J...-.F....-..7LJ....7.|..|.#.......|.#..|..F..||.....|.-..#....-J|.L.-.L.L...-..7.J..L.#L..
..............-....|.......#....J.7....L7L.|.#L-...L.....F..-.J...FJF....|...-.7|.-J......FJ.|..J.J..L....L....|.....F.7.7...-..7.L.......7#
..F.F..7.F.J.F--.J|.|.-.||.F-....7..F-..J...L..FJ...F.F..|.7....|...L--.|........L..JF..|....|L7.J.7..FJ|..J.-...|.7....|.....|..L.....7L...
#...............................-.......#.........#..........#....#.......#..#..L.J.......#................#...........L..J..J......#.......
"#;


fn main() {
    solve(&mut parse(HERRE_MIN_JE_BIG_MOMA));
}

fn solve(mainboard: &mut Mainboard) {
    
    'bigloop: loop {
        //println!("");
        //println!("");
        //println!("Big loop");
        //print(mainboard.clone());
        let mut addition: Option<(Position, Tile)> = None;
        'tinyloop: for (key, tile) in mainboard.0.iter() {
            
            if *tile != Tile::DamagedTrace {
                continue;
            }
            //println!("");
            //println!("im checking this in the tinyloop key={:?} tile={:?}", key, tile);

            let connectable_tiles: Vec<Tile> = vec![
                Tile::VerticalTrace,
                Tile::HorizontalTrace,
                Tile::CornerShapeF,
                Tile::CornerShape7,
                Tile::CornerShapeL,
                Tile::CornerShapeJ
            ];
            
            let filtered: Vec<Tile> = connectable_tiles.into_iter().clone().filter(|tilee| {
                //println!("");
                //println!("-- evaluate tilee={:?}", tilee);
                let neigbors = mainboard.neighbors(&key);
                //println!("-- My neigbors are these: {:?}", neigbors);

                // Does the receiver allow connection from THEIR perspective
                let requirements: Vec<(Direction, Tile)> = neigbors
                    .iter()
                    .copied()
                    .filter(investigate_requirements)
                    .collect();
                //println!("-- requirements {:?}", requirements);

                let strict_requirements: Vec<(Direction, Tile)> = requirements.iter().copied().filter(|(_, tile)| *tile != Tile::DamagedTrace).collect();                
                let wildcard_counter: Vec<(Direction, Tile)> = neigbors.iter().copied().filter(|(_, tile)| *tile == Tile::DamagedTrace).collect();

                //println!("-- requirements {:?} strict_requirements length={} wildcard_counter length={}", requirements, strict_requirements.len(), wildcard_counter.len());
                
                if strict_requirements.len() > 2 {
                    return false
                }
                
                if wildcard_counter.len() == 3 {
                    return false
                }

                if strict_requirements.len() == 1 && wildcard_counter.len() > 1 {
                    return false
                }

                if wildcard_counter.len() == 4 {
                    return false
                }
                if strict_requirements.len() == 2 {
                    return tilee.is_required_to_connect_to(strict_requirements[0].0) && tilee.is_required_to_connect_to(strict_requirements[1].0)
                }

                if wildcard_counter.len() == 2 {
                    return tilee.may_i_connect_dear_sir(wildcard_counter[0].0) && tilee.may_i_connect_dear_sir(wildcard_counter[1].0)
                }

                if strict_requirements.len() == 1 && wildcard_counter.len() == 1 {
                    return tilee.is_required_to_connect_to(strict_requirements[0].0) && tilee.may_i_connect_dear_sir(wildcard_counter[0].0)
                }

                panic!("Wait wat");
                // If i have only wildcards (and exactly two) its fine

                // Do i allow connection from MY perspective
                //let filtered_from: Vec<Direction> = neigbors.iter().copied().map(|(direction, _)| direction).collect();
                ////println!("I need to make sure i fit from my perspective tilee={:?} filtered_from={:?}", tilee, filtered_from);
                
                // Do i allow connection from MY perspective
                /*let sub_filtered_from: Vec<Direction> = strict_requirements.iter().copied().map(|(direction, _)| direction).collect();
                //println!("-- Sub filter experiment tilee={:?} sub_filtered_from={:?}", tilee, sub_filtered_from);
                
                if sub_filtered_from.len() != 2 {
                    return false
                }
                return tilee.is_required_to_connect_to(sub_filtered_from[0]) && tilee.is_required_to_connect_to(sub_filtered_from[1]);*/
                /*
                let both_present = tilee.can_connect_to(filtered_from[0]) && tilee.can_connect_to(filtered_from[1]);
                if !both_present {
                    return false
                }
                if filtered_from.len() != 2 {
                    return false
                }

                

                filtered.len() == 2
                */
                
            }).collect();

            //println!("these are the candidates after filtering = {:?}", filtered);

            if filtered.len() == 1 {
                //println!("storing");
                addition = Some((*key, filtered[0]));
                break 'tinyloop;
            }
        }
        if let Some((pos, tile)) = addition {
            //println!("Inserting pos={:?} tile={:?}", pos, tile);
            mainboard.0.insert(pos, tile);
            continue 'bigloop;
        } else {
            //println!("wat");
        }
        break 'bigloop;
    }
    
    println!("Placement complete - calculating score");

    let mut score: u64 = 0;
    for (pos, tile) in mainboard.0.clone() {
        let base_score: u64 = match tile {
            Tile::Obstruction => 0,
            Tile::DamagedTrace => 0,
            Tile::VerticalTrace => 2,
            Tile::HorizontalTrace => 3,
            Tile::CornerShapeF => 5,
            Tile::CornerShape7 => 7,
            Tile::CornerShapeL => 11,
            Tile::CornerShapeJ => 13,
        };
        let local_score = base_score * calculate_position_factor(&pos);
        //println!("pos={:?} tile={:?} local_score={:?}", pos, tile, local_score);
        score = score + local_score;
    }
    println!("Total score for mainboard: {}", score);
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

fn _can_connect_from(from_pos: &Position, to_pos: &Position, tile: &Tile) -> bool {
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
    for y in 0..biggest_x+1 {
        let mut tmp_line = String::new();
        for x in 0..biggest_x+1 {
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
    fn _from_direction(&self, direction: Direction) -> Position {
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
    fn _get_connected_positions(&self, pos: &Position) -> Option<(Position, Position)> {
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
    fn _connections(&self) -> Option<(Direction, Direction)> {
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
    fn is_required_to_connect_to(&self, direction: Direction) -> bool {
        match self {
            Tile::Obstruction => false,
            Tile::DamagedTrace => false,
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
    fn may_i_connect_dear_sir(&self, direction: Direction) -> bool {
        match self {
            Tile::Obstruction => false,
            Tile::DamagedTrace => true,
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

fn investigate_requirements(&(direction, tile): &(Direction, Tile)) -> bool {
    tile.is_required_to_connect_to(direction.inverse())
}

fn calculate_position_factor(pos: &Position) -> u64 {
    
    1 + (pos.y as u64) + (pos.x as u64 * 1000)

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scores() {
        assert_eq!(calculate_position_factor(&Position { x: 0, y: 0 }), 1);
        assert_eq!(calculate_position_factor(&Position { x: 2, y: 25 }), 2026);
        assert_eq!(calculate_position_factor(&Position { x: 2, y: 25 }) * 13, 26338);
    }
    /*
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
    */

    #[test]
    fn new_method() {
        let mainboard = parse(_TINY);

        let pos = &Position { x: 0, y: 0 };
        let neigbors = mainboard.neighbors(pos);
        println!("Neigbors of pos={:?} is {:?}", pos, neigbors);

        let filtered: Vec<(Direction, Tile)> = neigbors.iter().copied().filter(investigate_requirements).collect();
        println!("Filtered on if i can connect {:?}", filtered);
    }

    #[test]
    fn tiles() {
        assert_eq!(Tile::CornerShape7.is_required_to_connect_to(Direction::South), true);
        assert_eq!(Tile::CornerShape7.is_required_to_connect_to(Direction::North), false);
        assert_eq!(Tile::CornerShape7.is_required_to_connect_to(Direction::East), false);
        assert_eq!(Tile::CornerShape7.is_required_to_connect_to(Direction::West), true);
    }
}