fn main() {
    let input_path = "inputs/day04.txt";

    let input =
        std::fs::read_to_string(input_path).expect("Should have been able to read the input file");

    let input = input.trim();
    let ans1 = part1(&input);
    let ans2 = part2(&input);

    println!("Part 1: {ans1}");
    println!("Part 2: {ans2}");
}

fn check(barcode: &str, l: usize) -> bool {
    let mut pattern = barcode[0..l].chars().collect::<Vec<char>>();

    for start in (0..barcode.len()).step_by(l) {
        let end = std::cmp::min(start + l, barcode.len());

        for (a, b) in pattern.iter_mut().zip(barcode[start..end].chars()) {
            match (*a, b) {
                ('?', '?') => {}
                ('?', y) => *a = y,
                (_, '?') => {}
                (x, y) if x == y => {}
                _ => return false,
            }
        }
    }
    return true;
}

fn part1(input: &str) -> i64 {
    let mut ans = 0;
    for barcode in input.lines() {
        for l in 1..=barcode.len() {
            if check(barcode, l) {
                ans += l as i64;
                break;
            }
        }
    }
    return ans;
}

fn remove_newlines(input: &str) -> String {
    input.lines().collect::<String>()
}

fn part2(input: &str) -> i64 {
    let giant_barcode = remove_newlines(input);
    part1(&giant_barcode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example_works() {
        let example = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
?????????";
        assert_eq!(part1(example), 17);
    }
    #[test]
    fn part1_example2_works() {
        let example = "
r
go
g?
";
        assert_eq!(part1(example), 4);
    }
    #[test]
    fn part2_example_works() {
        let example = "
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";
        assert_eq!(part2(example), 16);
    }
}
