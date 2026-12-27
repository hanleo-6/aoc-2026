use std::collections::HashSet;

fn main() {
    let input_path = "inputs/day05.txt";

    let input =
        std::fs::read_to_string(input_path).expect("Should have been able to read the input file");

    let input = input.trim();
    let display1 = part1(&input);
    let display2 = part2(&input);

    println!("Part 1: {display1}");
    println!("Part 2: {display2}");
}

fn append(val: i64, display: &mut i64) {
    let mut s = display.to_string();
    s += &val.to_string();
    *display = s.parse::<i64>().unwrap();
}

fn mult(val: &str, display: &mut i64) {
    *display *= val.parse::<i64>().unwrap();
}

fn div(val: &str, display: &mut i64) {
    *display /= val.parse::<i64>().unwrap();
}

fn replace(from: &str, to: &str, display: &mut i64) {
    let mut s = display.to_string();
    s = s.replace(from, to);
    *display = s.parse::<i64>().unwrap();
}

fn convert_to_octal(display: &mut i64) {
    *display = format!("{display:o}").parse::<i64>().unwrap();
}

fn bksp(display: &mut i64) {
    let mut s = display.to_string();
    s.remove(s.len() - 1);
    if s.len() <= 0 {
        *display = 0;
        return;
    }
    *display = s.parse::<i64>().unwrap();
}

fn apply_button(input: &str, display: &mut i64) {
    let inner = input.trim_matches(['[', ']']);

    match inner {
        "oct" => convert_to_octal(display),
        "bksp" => bksp(display),
        _ => {
            if let Some(rest) = inner.strip_prefix('*') {
                mult(rest, display);
            } else if let Some(rest) = inner.strip_prefix('/') {
                div(rest, display);
            } else if let Some((from, to)) = inner.split_once("->") {
                replace(from, to, display);
            } else if let Ok(n) = inner.parse::<i64>() {
                append(n, display);
            }
        }
    }
}

fn press(input: &str, display: &mut i64, seen: &mut HashSet<i64>, count: i64) -> i64 {
    let mut ans = 0;
    if count == 0 {
        return ans;
    }
    for button in input.split(' ') {
        let old_display = display.clone();
        apply_button(button, display);
        if !seen.contains(display) {
            ans += *display;
            seen.insert(*display);
        }
        ans += press(input, display, seen, count - 1);
        *display = old_display;
    }
    ans
}

fn press_while_compiling(input: &str, display: &mut i64, seen: &mut HashSet<i64>) -> i64 {
    let mut ans = 0;
    for button in input.split(' ') {
        let old_display = display.clone();
        apply_button(button, display);
        if *display > 9999 {
            *display = old_display;
            continue;
        }
        if !seen.contains(display) {
            ans += *display;
            seen.insert(*display);
            ans += press_while_compiling(input, display, seen);
        }
        *display = old_display;
    }
    ans
}

fn part1(input: &str) -> i64 {
    let mut ans: i64 = 0;
    ans = press(input, &mut ans, &mut HashSet::new(), 3);
    ans
}

fn part2(input: &str) -> i64 {
    let mut ans: i64 = 0;
    ans = press_while_compiling(input, &mut ans, &mut HashSet::new());
    ans
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example_works() {
        let example = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part1(example), 4268);
    }

    #[test]
    fn part2_example_works() {
        let example = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part2(example), 35332647);
    }
}
