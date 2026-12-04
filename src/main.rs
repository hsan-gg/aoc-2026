use crate::problems::day3::{part1, part2};
use std::time::Instant;

mod problems;

fn main() {
    let input = include_str!("inputs/day3.txt");
    let start = Instant::now();

    let p1 = part1(input);

    let duration = start.elapsed();

    println!("part1: {p1}");
    println!("duration: {duration:?}");

    let start = Instant::now();

    let p2 = part2(input);

    let duration = start.elapsed();

    println!("part2: {p2}");
    println!("duration: {duration:?}");
}
