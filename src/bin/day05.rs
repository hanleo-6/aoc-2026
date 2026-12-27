use std::collections::HashSet;

enum Button {
    Append(i64),
    Mult(i64),
    Div(i64),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Button {
    fn parse(input: &str) -> Self {
        let inner = input.trim_matches(['[', ']']);
        match inner {
            "oct" => Button::Oct,
            "bksp" => Button::Bksp,
            _ => {
                if let Some(rest) = inner.strip_prefix('*') {
                    Button::Mult(rest.parse().unwrap())
                } else if let Some(rest) = inner.strip_prefix('/') {
                    Button::Div(rest.parse().unwrap())
                } else if let Some((from, to)) = inner.split_once("->") {
                    Button::Replace(from.to_string(), to.to_string())
                } else if let Ok(n) = inner.parse::<i64>() {
                    Button::Append(n)
                } else {
                    panic!("invalid button type: {input}")
                }
            }
        }
    }

    fn apply(&self, display: i64) -> i64 {
        match self {
            Button::Append(n) => display * 10 + n,
            Button::Mult(n) => display * n,
            Button::Div(n) => display / n,
            Button::Replace(from, to) => display
                .to_string()
                .replace(from, to)
                .parse::<i64>()
                .unwrap(),
            Button::Oct => format!("{display:o}").parse::<i64>().unwrap(),
            Button::Bksp => display / 10,
        }
    }
}

fn main() {
    let input_path = "inputs/day05.txt";

    let input =
        std::fs::read_to_string(input_path).expect("Should have been able to read the input file");

    let input = input.trim();
    let display1 = part1(input);
    let display2 = part2(input);

    println!("Part 1: {display1}");
    println!("Part 2: {display2}");
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input.split_whitespace().map(Button::parse).collect()
}

fn press(buttons: &[Button], display: i64, seen: &mut HashSet<i64>, count: usize) {
    if count == 0 {
        return;
    }
    for button in buttons {
        let next = button.apply(display);
        let _ = seen.insert(next);
        press(buttons, next, seen, count - 1);
    }
}

fn press_while_compiling(buttons: &[Button], display: i64, seen: &mut HashSet<i64>) {
    for button in buttons {
        let next = button.apply(display);
        if next > 9999 {
            continue;
        }
        if seen.insert(next) {
            press_while_compiling(buttons, next, seen);
        }
    }
}

fn part1(input: &str) -> i64 {
    let buttons = parse_buttons(input);
    let mut seen: HashSet<i64> = HashSet::new();
    press(&buttons, 0, &mut seen, 3);
    seen.iter().sum()
}

fn part2(input: &str) -> i64 {
    let buttons = parse_buttons(input);
    let mut seen: HashSet<i64> = HashSet::new();
    press_while_compiling(&buttons, 0, &mut seen);
    seen.iter().sum()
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
