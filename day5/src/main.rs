use std::{collections::HashSet, str::FromStr};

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
    println!("Hello, world!");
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

#[tracing::instrument(ret, level = "debug")]
fn parse_button(input: &str) -> IResult<&str, Button> {
    delimited(
        char('['),
        alt((
            tag("bksp").map(|_| Button::Backspace),
            tag("oct").map(|_| Button::Octal),
            preceded(tag("*"), u32).map(|n| Button::Multiply(n)),
            preceded(tag("/"), u32).map(|n| Button::Divide(n)),
            separated_pair(u32, tag("->"), u32).map(|(from, to)| Button::Replace(from, to)),
            u32.map(|n| Button::Append(n)),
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

fn calculate_possible_numbers(buttons: Buttons) -> anyhow::Result<u32> {
    let all_numbers: HashSet<u32> = HashSet::default();
    // single button sequences
    todo!()
}

#[derive(Debug, Default)]
struct Microwave {
    value: u32,
}

impl Microwave {
    #[tracing::instrument(ret, level = "debug")]
    fn press_button(&mut self, button: Button) -> u32 {
        match button {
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
        let mut m = Microwave::default();
        assert_eq!(5, m.press_button(Button::Append(5)));
        assert_eq!(56, m.press_button(Button::Append(6)));
        assert_eq!(560, m.press_button(Button::Append(0)));
    }

    #[test]
    fn test_multiply() {
        let mut m = Microwave::default();
        assert_eq!(0, m.press_button(Button::Multiply(11)));
        let mut m = Microwave { value: 123 };
        assert_eq!(1353, m.press_button(Button::Multiply(11)));
    }

    #[test]
    fn test_divide() {
        let mut m = Microwave::default();
        assert_eq!(0, m.press_button(Button::Divide(11)));
        let mut m = Microwave { value: 118 };
        assert_eq!(16, m.press_button(Button::Divide(7)));
        assert_eq!(2, m.press_button(Button::Divide(7)));
    }

    #[test]
    fn test_octal() {
        let mut m = Microwave { value: 123 };
        assert_eq!(173, m.press_button(Button::Octal));
        assert_eq!(255, m.press_button(Button::Octal));
    }

    #[test]
    fn test_backspace() {
        let mut m = Microwave { value: 321 };
        assert_eq!(32, m.press_button(Button::Backspace));
        assert_eq!(3, m.press_button(Button::Backspace));
        assert_eq!(0, m.press_button(Button::Backspace));
        assert_eq!(0, m.press_button(Button::Backspace));
    }

    #[test]
    fn test_replace() {
        let mut m = Microwave { value: 0 };
        assert_eq!(8, m.press_button(Button::Replace(0, 8)));
        let mut m = Microwave { value: 101 };
        assert_eq!(808, m.press_button(Button::Replace(1, 8)));
        assert_eq!(808, m.press_button(Button::Replace(1, 6)));
    }
}
