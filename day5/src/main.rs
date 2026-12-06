use std::{
    collections::{HashSet, VecDeque},
    iter::repeat_n,
    str::FromStr,
};

use anyhow::anyhow;
use itertools::Itertools;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, space1, u32},
    combinator::all_consuming,
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};

fn main() {
    let infile = std::env::args()
        .nth(1)
        .expect("Please specify the input filename on the commandline");
    let contents = std::fs::read_to_string(infile).expect("Failed to read file");
    let buttons: Buttons = contents.parse().expect("Failed to parse buttons");
    let sum = calculate_possible_numbers(buttons.clone(), 3)
        .expect("Failed to calculate possible numbers");
    println!("Part 1: {sum}");
    let sum =
        calculate_possible_numbers_part_2(buttons).expect("Failed to calculate possible numbers");
    println!("Part 2: {sum}");
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

#[tracing::instrument(ret, level = "trace")]
fn parse_button(input: &str) -> IResult<&str, Button> {
    delimited(
        char('['),
        alt((
            tag("bksp").map(|_| Button::Backspace),
            tag("oct").map(|_| Button::Octal),
            preceded(tag("*"), u32).map(Button::Multiply),
            preceded(tag("/"), u32).map(Button::Divide),
            separated_pair(u32, tag("->"), u32).map(|(from, to)| Button::Replace(from, to)),
            u32.map(Button::Append),
        )),
        char(']'),
    )
    .parse(input)
}

#[derive(Debug, Clone)]
struct Buttons(pub Vec<Button>);

impl FromStr for Buttons {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        all_consuming(parse_buttons)
            .parse(s.trim())
            .map_err(|e| e.to_owned().into())
            .map(|(_, buttons)| buttons)
    }
}

#[tracing::instrument(ret, level = "debug")]
fn parse_buttons(input: &str) -> IResult<&str, Buttons> {
    separated_list1(space1, parse_button)
        .map(Buttons)
        .parse(input)
}

#[derive(Debug, Default)]
struct Microwave {
    value: u32,
}

impl Microwave {
    #[tracing::instrument(ret, level = "trace")]
    fn press_button(&mut self, button: &Button) -> u32 {
        match *button {
            Button::Append(n) => {
                if self.value == 0 {
                    self.value = n
                } else {
                    self.value = self.value * 10 + n
                }
            }
            Button::Multiply(n) => self.value *= n,
            Button::Divide(n) => self.value /= n,
            Button::Replace(from, to) => {
                let str_repr = format!("{}", self.value);
                let str_repr = str_repr.replace(
                    char::from_digit(from, 10).expect("Unable to convert digit to char"),
                    &char::from_digit(to, 10)
                        .expect("Unable to convert digit to char")
                        .to_string(),
                );
                self.value = str_repr
                    .parse::<u32>()
                    .expect("Failed to parse replaced string");
            }
            Button::Octal => {
                self.value = format!("{:o}", self.value)
                    .parse::<u32>()
                    .expect("Failed to parse integer from octal")
            }
            Button::Backspace => self.value /= 10,
        }
        self.value
    }

    #[tracing::instrument(ret, level = "debug")]
    fn press_buttons(&mut self, buttons: &[Button]) -> anyhow::Result<u32> {
        for button in buttons {
            if self.press_button(button) > 9999 {
                return Err(anyhow::anyhow!("button press exceeded 4 digits"));
            }
        }
        Ok(self.value)
    }
}

#[tracing::instrument(ret, skip(buttons), level = "debug")]
fn calculate_possible_numbers(buttons: Buttons, presses: u32) -> anyhow::Result<u32> {
    let mut all_numbers: HashSet<u32> = HashSet::default();
    // 0 buttons presses automatically gets a value of 0
    all_numbers.insert(0);
    for n in 1..=presses {
        tracing::debug!("finding all numbers with {n} button presses");
        let values = repeat_n(buttons.0.clone().into_iter(), n.try_into().unwrap())
            .multi_cartesian_product()
            .map(|b| {
                let mut m = Microwave::default();
                let res = m.press_buttons(&b);
                tracing::debug!(?b, ?res);
                res
            })
            .collect::<anyhow::Result<HashSet<_>>>()?;
        all_numbers.extend(values);
    }
    tracing::debug!(?all_numbers);
    Ok(all_numbers.into_iter().sum())
}

#[tracing::instrument(ret, skip(buttons), level = "debug")]
fn calculate_possible_numbers_part_2(buttons: Buttons) -> anyhow::Result<u32> {
    let mut all_numbers: HashSet<u32> = HashSet::default();
    // 0 buttons presses automatically gets a value of 0
    all_numbers.insert(0);
    let mut options = buttons
        .0
        .clone()
        .into_iter()
        .map(|b| vec![b])
        .collect::<VecDeque<_>>();
    while let Some(path) = options.pop_front() {
        let mut m = Microwave::default();
        if let Ok(val) = m.press_buttons(path.as_slice()) {
            tracing::trace!(?path, val);
            // if we've already seen this number than we can't produce any
            // additional unique numbers by simply pressing more buttons
            if all_numbers.insert(val) {
                // evaluate all buttons after this since it didn't exceed 4 digits
                options.extend(buttons.0.clone().into_iter().map(|b| {
                    let mut newpath = path.clone();
                    newpath.push(b);
                    newpath
                }));
            }
            tracing::trace!(noptionsleft = options.len(), found = all_numbers.len());
        } else {
            tracing::debug!(?path, "button press exceeded 4 digits, aborting branch")
        }
    }
    tracing::debug!(?all_numbers);
    Ok(all_numbers.into_iter().sum())
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_parsing() {
        _ = tracing_subscriber::fmt::try_init();
        let buttons: Buttons = INPUT.parse().expect("Failed to parse");
        assert_eq!(buttons.0.len(), 6);
        assert_eq!(buttons.0[0], Button::Append(9));
        assert_eq!(buttons.0[1], Button::Multiply(9));
        assert_eq!(buttons.0[2], Button::Divide(2));
        assert_eq!(buttons.0[3], Button::Replace(1, 9));
        assert_eq!(buttons.0[4], Button::Octal);
        assert_eq!(buttons.0[5], Button::Backspace);
    }

    #[test]
    fn test_append() {
        _ = tracing_subscriber::fmt::try_init();
        let mut m = Microwave::default();
        assert_eq!(5, m.press_button(&Button::Append(5)));
        assert_eq!(56, m.press_button(&Button::Append(6)));
        assert_eq!(560, m.press_button(&Button::Append(0)));
    }

    #[test]
    fn test_multiply() {
        _ = tracing_subscriber::fmt::try_init();
        let mut m = Microwave::default();
        assert_eq!(0, m.press_button(&Button::Multiply(11)));
        let mut m = Microwave { value: 123 };
        assert_eq!(1353, m.press_button(&Button::Multiply(11)));
    }

    #[test]
    fn test_divide() {
        _ = tracing_subscriber::fmt::try_init();
        let mut m = Microwave::default();
        assert_eq!(0, m.press_button(&Button::Divide(11)));
        let mut m = Microwave { value: 118 };
        assert_eq!(16, m.press_button(&Button::Divide(7)));
        assert_eq!(2, m.press_button(&Button::Divide(7)));
    }

    #[test]
    fn test_octal() {
        _ = tracing_subscriber::fmt::try_init();
        let mut m = Microwave { value: 123 };
        assert_eq!(173, m.press_button(&Button::Octal));
        assert_eq!(255, m.press_button(&Button::Octal));
    }

    #[test]
    fn test_backspace() {
        _ = tracing_subscriber::fmt::try_init();
        let mut m = Microwave { value: 321 };
        assert_eq!(32, m.press_button(&Button::Backspace));
        assert_eq!(3, m.press_button(&Button::Backspace));
        assert_eq!(0, m.press_button(&Button::Backspace));
        assert_eq!(0, m.press_button(&Button::Backspace));
    }

    #[test]
    fn test_replace() {
        _ = tracing_subscriber::fmt::try_init();
        let mut m = Microwave { value: 0 };
        assert_eq!(8, m.press_button(&Button::Replace(0, 8)));
        let mut m = Microwave { value: 101 };
        assert_eq!(808, m.press_button(&Button::Replace(1, 8)));
        assert_eq!(808, m.press_button(&Button::Replace(1, 8)));
    }

    #[test]
    fn test_combinations() {
        _ = tracing_subscriber::fmt::try_init();
        let buttons: Buttons = INPUT.parse().expect("Failed to parse");
        let sum =
            calculate_possible_numbers(buttons, 3).expect("Failed to calculate possible numbers");
        assert_eq!(sum, 4268)
    }

    #[test]
    fn test_combinations_part_2() {
        _ = tracing_subscriber::fmt::try_init();
        let buttons: Buttons = INPUT.parse().expect("Failed to parse");
        let sum = calculate_possible_numbers_part_2(buttons)
            .expect("Failed to calculate possible numbers");
        assert_eq!(sum, 35332647)
    }
}
