fn main() {
    let input_path = "inputs/day03.txt";

    let input =
        std::fs::read_to_string(input_path).expect("Should have been able to read the input file");

    let grid = parse_grid(&input);
    let ans1 = part1(&grid);
    let ans2 = part2(&grid);

    println!("Part 1: {ans1}");
    println!("Part 2: {ans2}");
}

fn print_grid<T: std::fmt::Display>(grid: &[Vec<T>]) {
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            print!("{}", grid[y][x]);
        }
        println!();
    }
}

fn parse_grid(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect()
}

fn in_bounds<T>(grid: &Vec<Vec<T>>, y: usize, x: usize) -> bool {
    y < grid.len() && x < grid[0].len()
}

fn get_cell<T: Copy>(grid: &Vec<Vec<T>>, y: isize, x: isize) -> Option<T> {
    if y >= 0 && x >= 0 {
        return grid
            .get(y as usize)
            .and_then(|row| row.get(x as usize))
            .copied();
    }
    return None;
}

fn check_square(grid: &Vec<Vec<char>>, sy: usize, sx: usize) -> i64 {
    let mut res = 0;
    for x in (sx + 1)..grid[0].len() {
        if grid[sy][x] == '#' {
            let ny = sy + (x - sx);
            if in_bounds(grid, ny, sx) && grid[ny][sx] == '#' && grid[ny][x] == '#' {
                // then every coord of potential square is in bounds
                res += 1;
            }
        }
    }
    return res;
}

fn check_rotated_square(grid: &Vec<Vec<char>>, sy: usize, sx: usize) -> i64 {
    let mut res = 0;
    let sy = sy as isize;
    let sx = sx as isize;
    let height = grid.len() as isize;
    let width = grid[0].len() as isize;
    for y in sy..height {
        for x in sx + 1..width {
            let dy = y - sy;
            let dx = x - sx;
            if get_cell(grid, y, x) == Some('#')
                && get_cell(grid, sy + dx, sx - dy) == Some('#')
                && get_cell(grid, y + dx, x - dy) == Some('#')
            {
                println!("{y}, {x}, {}, {}, {}, {}", sy + dx, sx - dy, y + dx, x - dy);
                res += 1;
            }
        }
    }
    return res;
}

fn part1(grid: &Vec<Vec<char>>) -> i64 {
    let mut ans = 0;
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if grid[y][x] == '#' {
                ans += check_square(grid, y, x)
            }
        }
    }
    return ans;
}

fn part2(grid: &Vec<Vec<char>>) -> i64 {
    let mut ans = 0;
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if grid[y][x] == '#' {
                ans += check_rotated_square(grid, y, x)
            }
        }
    }
    return ans;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example_works() {
        let example = "#...#..
            .......
            ..#...#
            .......
            #...#..
            .......
            ..#...#";
        assert_eq!(part1(&parse_grid(example)), 2);
    }

    #[test]
    fn part1_example2_works() {
        let example = "#####
            #####
            #####
            #####
            #####";
        assert_eq!(part1(&parse_grid(example)), 30);
    }
    #[test]
    fn part2_example_works() {
        let example = "..#....
            ....#..
            .#....#
            ...#...
            #....#.
            ..#....
            ....#..";
        assert_eq!(part2(&parse_grid(example)), 6);
    }
    #[test]
    fn part2_example2_works() {
        let example = "#######
            #######
            #######
            #######
            #######
            #######
            #######";
        assert_eq!(part2(&parse_grid(example)), 196);
    }
}
