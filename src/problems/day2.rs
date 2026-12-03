use std::collections::HashMap;

#[allow(unused)]
pub fn part1(input: &str) -> usize {
    let w = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let letters: Vec<char> = input.trim().chars().collect();
    let mut d = 0;
    let mut prev = 'r';
    for curr in letters {
        let x = w.get(&prev).unwrap();
        let y = w.get(&curr).unwrap();
        if x < y {
            d += y - x;
        } else {
            d += 6 + y - x; // 6 is window len
        }
        prev = curr;
    }
    d
}
#[allow(unused)]
pub fn part2(input: &str) -> usize {
    let mut w = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let mut letters: Vec<char> = input.trim().chars().collect();
    let mut d = 0;
    let mut prev = 'r';
    while !letters.is_empty() {
        let mut idx = 0;
        let mut mx = 0;
        for (i, c) in letters.iter().enumerate() {
            let dist = distance(&w, &prev, c);
            if dist == 6 {
                idx = i;
                mx = dist;
                break;
            } else if dist > mx {
                mx = dist;
                idx = i;
            }
        }
        d += mx;
        prev = letters.remove(idx);
    }
    d
}
fn distance(w: &HashMap<char, usize>, prev: &char, curr: &char) -> usize {
    let x = w.get(prev).unwrap();
    let y = w.get(curr).unwrap();
    if x < y {
        return y - x;
    }
    6 + y - x
}
