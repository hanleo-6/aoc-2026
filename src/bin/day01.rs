use std::collections::HashMap;

fn main() {
    let input_path = "inputs/day01.txt";

    let input = std::fs::read_to_string(input_path)
        .expect("Should have been able to read the input file");

    let ans1 = part1(&input);
    let ans2 = part2(&input);

    println!("Part 1: {ans1}");
    println!("Part 2: {ans2}");
}

fn part1(input: &str) -> i64 {
    let ids = input.trim().lines();
    let mut count_map = HashMap::new();
    for id_str in ids {
        *count_map.entry(id_str.trim()).or_insert(0) += 1;
    }
    let mut counts = count_map.into_iter().collect::<Vec<_>>();
    counts.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    counts.truncate(3);

    let mut ans = 1;
    for (id, _) in counts {
        ans *= match id.parse::<i64>() {
            Ok(n) => n,
            Err(_) => 1,
        };
    }
    return ans;
}

fn part2(input: &str) -> i64 {
    let ids = input.trim().lines();
    let mut count_map = HashMap::new();
    for id_str in ids {
        *count_map.entry(id_str.trim()).or_insert(0) += 1;
    }
    let mut counts = count_map.into_iter().collect::<Vec<_>>();
    counts.sort_by_key(|(_, count)| *count);
    counts.truncate(3);

    let mut ans = 1;
    for (id, _) in counts {
        ans *= match id.parse::<i64>() {
            Ok(n) => n,
            Err(_) => 1,
        };
    }
    return ans;
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_works() {
        let example =
            "57
            57
            55
            57
            76
            78
            57
            45
            43
            78
            43
            76
            43
            78
            57
            45
            57
            76
            43
            43
            76
            ";
        assert_eq!(part1(example), 186276);
        assert_eq!(part2(example), 193050);
    }
}
