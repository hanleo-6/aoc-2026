use std::collections::HashMap;

fn main() {
    let input_path = "inputs/day02.txt";

    let input =
        std::fs::read_to_string(input_path).expect("Should have been able to read the input file");

    let program = input.trim();
    let ans1 = part1(&program);
    let ans2 = part2(&program);

    println!("Part 1: {ans1}");
    println!("Part 2: {ans2}");
}

fn colour_map(colour: char) -> i64 {
    return match colour {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => -1,
    };
}

const NUM_COLOURS: i64 = 6;

fn part1(program: &str) -> i64 {
    let mut ans = 0;
    let mut cur_pos = 1;
    for colour in program.chars() {
        let next_pos = colour_map(colour);
        if next_pos == cur_pos {
            ans += 6;
        } else {
            ans += (next_pos - cur_pos).rem_euclid(NUM_COLOURS);
        }
        cur_pos = next_pos;
    }
    return ans;
}

fn part2(program: &str) -> i64 {
    let mut new_program = String::new();

    let mut count_map = HashMap::new();
    for colour in program.chars() {
        *count_map.entry(colour).or_insert(0) += 1;
    }
    for colour in "rvbgyo".chars() {
        new_program.push_str(
            &std::iter::repeat_n(colour, count_map.get(&colour).copied().unwrap_or(0))
                .collect::<String>(),
        );
    }

    return part1(&new_program);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example_works() {
        let example = "obbvb";
        assert_eq!(part1(example), 16);
    }
    #[test]
    fn part2_example_works() {
        let example = "roygbvroygbvroygbv";
        assert_eq!(part2(example), 103);
    }
}
