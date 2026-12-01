use std::{cmp::Reverse, collections::HashMap};

#[allow(unused)]
pub fn part1(input: &str) -> usize {
    let input = include_str!("../inputs/day1.txt");
    let mut occ: HashMap<usize, usize> = HashMap::new();
    for line in input.lines() {
        let n = line.parse::<usize>().unwrap();
        let v = occ.entry(n).or_insert(1);
        *v += 1;
    }
    let mut tuples: Vec<_> = occ.into_iter().collect();
    tuples.sort_by_key(|a| Reverse(a.1));
    let a = tuples[0].0;
    let b = tuples[1].0;
    let c = tuples[2].0;
    a * b * c
}

#[allow(unused)]
pub fn part2(input: &str) -> usize {
    let input = include_str!("../inputs/day1.txt");
    let mut occ: HashMap<usize, usize> = HashMap::new();
    for line in input.lines() {
        let n = line.parse::<usize>().unwrap();
        let v = occ.entry(n).or_insert(1);
        *v += 1;
    }
    let mut tuples: Vec<_> = occ.into_iter().collect();
    tuples.sort_by_key(|a| a.1);
    let a = tuples[0].0;
    let b = tuples[1].0;
    let c = tuples[2].0;
    a * b * c
}
