#[allow(unused)]
pub fn part1(input: &str) -> usize {
    let grid: Vec<Vec<char>> = input.lines().map(|l| l.trim().chars().collect()).collect();
    let n = grid.len();
    let m = grid[0].len();
    let mut squares = 0;
    for i in 0..n - 1 {
        for j in 0..m - 1 {
            if grid[i][j] == '#' {
                for d in 1..(n - i).min(m - j) {
                    if grid[i + d][j] == '#' && grid[i][j + d] == '#' && grid[i + d][j + d] == '#' {
                        squares += 1;
                    }
                }
            }
        }
    }
    squares
}
#[allow(unused)]
pub fn part2(input: &str) -> usize {
    let grid: Vec<Vec<char>> = input.lines().map(|l| l.trim().chars().collect()).collect();
    let n = grid.len();
    let m = grid[0].len();
    let mut squares = 0;
    for y in 0..n - 1 {
        for x in 0..m - 1 {
            if grid[y][x] == '#' {
                for dy in 0..n - y {
                    for dx in 1..m - x {
                        if grid[y + dy][x + dx] == '#'
                            && x >= dy
                            && y + dx + dy < n
                            && grid[y + dx][x - dy] == '#'
                            && grid[y + dx + dy][x + dx - dy] == '#'
                        {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    squares
}
