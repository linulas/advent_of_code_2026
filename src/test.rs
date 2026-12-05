use crate::solutions::day_04::Containers;
// vim:foldmethod=marker
use crate::day::Solution;
use crate::solutions::day_01::Inventory;
use crate::solutions::day_02::Robot;
use crate::solutions::day_03::Forrest;

// NOTE: do not remove the '// day x::' it will break importing the day with the cli.

#[test]
fn day_01() {
    let mut solution = Inventory::new(include_str!("input/01_test.txt"));
    assert_eq!(solution.part_one(), 186276);
    assert_eq!(solution.part_two(), 193050);
}

#[test]
fn day_02() {
    let mut solution = Robot::new(include_str!("input/02_test.txt"));
    assert_eq!(solution.part_one(), 16);
    solution = Robot::new("rybryb");
    assert_eq!(solution.part_two(), 32);
}

// {{{ day_03
#[test]
fn day_03() {
    let mut solution = Forrest::new(include_str!("input/03_test.txt"));
    assert_eq!(solution.part_one(), 1);
    let mut input = ".#..#
.....
.....
.#..#
.....";
    solution = Forrest::new(input);
    assert_eq!(solution.part_one(), 1);
    input = ".#..#
.....
.....
.#..#
.....";
    solution = Forrest::new(input);
    assert_eq!(solution.part_one(), 1);
    input = ".....
.....
.##..
.##..
.....";
    solution = Forrest::new(input);
    assert_eq!(solution.part_one(), 1);
    input = "#.###
.##.#
##.##
.#.#.
.##.#";
    solution = Forrest::new(input);
    assert_eq!(solution.part_one(), 1);
    input = "#..#
.##.
.##.
#..#";
    solution = Forrest::new(input);
    assert_eq!(solution.part_one(), 2);
    input = "#...#
.....
..#.#
.....
#.#.#";
    solution = Forrest::new(input);
    assert_eq!(solution.part_one(), 2);
    input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
    solution = Forrest::new(input);
    assert_eq!(solution.part_one(), 2);
    input = ".##..
.##.#
.....
#.##.
..##.";
    solution = Forrest::new(input);
    assert_eq!(solution.part_one(), 2);
    input = "#.#.#
.....
#.#.#
.....
#.#.#";
    solution = Forrest::new(input);
    assert_eq!(solution.part_one(), 5);
    input = "#####
#####
#####
#####
#####";
    solution = Forrest::new(input);
    assert_eq!(solution.part_one(), 30);

    input = "#...#
.....
.....
.....
#...#";
    solution = Forrest::new(input);
    assert_eq!(solution.part_two(), 1);
    input = ".#...
....#
.....
#....
...#.";
    solution = Forrest::new(input);
    assert_eq!(solution.part_two(), 1);
    input = "..#..
.....
#...#
.....
..#..";
    solution = Forrest::new(input);
    assert_eq!(solution.part_two(), 1);
    input = "....#..
.......
#......
.......
......#
.......
..#....";
    solution = Forrest::new(input);
    assert_eq!(solution.part_two(), 1);
    input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
    solution = Forrest::new(input);
    assert_eq!(solution.part_two(), 6);
    input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
    solution = Forrest::new(input);
    assert_eq!(solution.part_two(), 6);
    input = "#.###
.##.#
##.##
.#.#.
.##.#";
    solution = Forrest::new(input);
    assert_eq!(solution.part_two(), 5);
    input = "#######
#######
#######
#######
#######
#######
#######";
    solution = Forrest::new(input);
    assert_eq!(solution.part_two(), 196);
}
// }}}

#[test]
fn day_04() {
    let mut solution = Containers::new(include_str!("input/04_test.txt"));
    assert_eq!(solution.part_one(), 16);
    solution = Containers::new(include_str!("input/04_test_2.txt"));
    assert_eq!(solution.part_two(), 16);
}

#[test]
fn day_05() {
    todo!(); // day 5::
}

#[test]
fn day_06() {
    todo!(); // day 6::
}

#[test]
fn day_07() {
    todo!(); // day 7::
}

#[test]
fn day_08() {
    todo!(); // day 8::
}

#[test]
fn day_09() {
    todo!(); // day 9::
}

#[test]
fn day_10() {
    todo!(); // day 10::
}

#[test]
fn day_11() {
    todo!(); // day 11::
}

#[test]
fn day_12() {
    todo!(); // day 12::
}

#[test]
fn day_13() {
    todo!(); // day 13::
}

#[test]
fn day_14() {
    todo!(); // day 14::
}

#[test]
fn day_15() {
    todo!(); // day 15::
}

#[test]
fn day_16() {
    todo!(); // day 16::
}

#[test]
fn day_17() {
    todo!(); // day 17::
}

#[test]
fn day_18() {
    todo!(); // day 18::
}

#[test]
fn day_19() {
    todo!(); // day 19::
}

#[test]
fn day_20() {
    todo!(); // day 20::
}

#[test]
fn day_21() {
    todo!(); // day 21::
}

#[test]
fn day_22() {
    todo!(); // day 22::
}

#[test]
fn day_23() {
    todo!(); // day 23::
}

#[test]
fn day_24() {
    todo!(); // day 24::
}

#[test]
fn day_25() {
    todo!(); // day 25::
}
