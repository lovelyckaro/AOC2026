use std::collections::{HashSet, VecDeque};
use winnow::{
    Parser, Result,
    ascii::digit1,
    combinator::{alt, delimited, eof, preceded, separated},
    error::ContextError,
};

use crate::SolutionError;

pub(crate) fn part1(input: &str) -> Result<String, SolutionError> {
    let buttons = parse_input(input)?;
    let seen = explore(0, 3, buttons);
    Ok(format!("{}", seen.into_iter().sum::<usize>()))
}

pub(crate) fn part2(input: &str) -> Result<String, SolutionError> {
    let buttons = parse_input(input)?;
    let seen = explore(0, usize::MAX, buttons);
    Ok(format!("{}", seen.into_iter().sum::<usize>()))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Button {
    Digit(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Backspace,
}

fn decimal(digits: &mut &str) -> Result<usize> {
    digit1.parse_to().parse_next(digits)
}

fn brackets<'i, O, P>(inner: P) -> impl Parser<&'i str, O, ContextError>
where
    P: Parser<&'i str, O, ContextError>,
{
    delimited('[', inner, ']')
}

fn digit_button(inp: &mut &str) -> Result<Button> {
    brackets(decimal).map(Button::Digit).parse_next(inp)
}

fn mul_button(inp: &mut &str) -> Result<Button> {
    let mul = preceded('*', decimal);
    brackets(mul).map(Button::Mul).parse_next(inp)
}

fn div_button(inp: &mut &str) -> Result<Button> {
    let div = preceded('/', decimal);
    brackets(div).map(Button::Div).parse_next(inp)
}

fn oct_button(inp: &mut &str) -> Result<Button> {
    brackets("oct").map(|_| Button::Oct).parse_next(inp)
}

fn replace_button(inp: &mut &str) -> Result<Button> {
    brackets((decimal, preceded("->", decimal)))
        .map(|(d, r)| Button::Replace(d, r))
        .parse_next(inp)
}

fn backspace_button(inp: &mut &str) -> Result<Button> {
    brackets("bksp").map(|_| Button::Backspace).parse_next(inp)
}

fn button(inp: &mut &str) -> Result<Button> {
    alt((
        digit_button,
        mul_button,
        div_button,
        replace_button,
        oct_button,
        backspace_button,
    ))
    .parse_next(inp)
}

fn parse_input(input: &str) -> Result<HashSet<Button>, SolutionError> {
    let mut buttons_parser = (separated(1.., button, " "), '\n', eof).map(|(bs, _, _)| bs);
    let buttons: Result<HashSet<Button>, _> = buttons_parser.parse(input);
    match buttons {
        Ok(buttons) => Ok(buttons),
        Err(e) => Err(format!("Failed to parse buttons: {}", e).into()),
    }
}

fn explore(init: usize, max_steps: usize, buttons: HashSet<Button>) -> HashSet<usize> {
    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back((0, init));
    while let Some((level, val)) = queue.pop_front() {
        if level > max_steps {
            break;
        }
        seen.insert(val);
        for button in &buttons {
            let next = eval(val, button);
            if !seen.contains(&next) && next < 10000 {
                queue.push_back((level + 1, next));
            }
        }
    }
    seen
}

fn eval(val: usize, button: &Button) -> usize {
    match button {
        Button::Digit(d) => val * 10 + *d,
        Button::Mul(d) => val * *d,
        Button::Div(d) => val / *d,
        Button::Replace(digit, replacement) => replace(val, digit, replacement),
        Button::Oct => format!("{:o}", val).parse().unwrap_or(0),
        Button::Backspace => val / 10,
    }
}

fn replace(val: usize, digit: &usize, replacement: &usize) -> usize {
    let digit = char::from_digit(*digit as u32, 10).unwrap();
    let replacement = char::from_digit(*replacement as u32, 10).unwrap();
    let val_str = val.to_string();
    val_str
        .replace(digit, &replacement.to_string())
        .parse()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_replace() {
        assert_eq!(replace(1234, &1, &9), 9234);
        assert_eq!(replace(1111, &1, &0), 0);
    }

    #[test]
    fn test_eval() {
        assert_eq!(eval(0, &Button::Digit(1)), 1);
        assert_eq!(eval(1, &Button::Digit(1)), 11);
        assert_eq!(eval(3, &Button::Mul(5)), 15);
    }

    #[test]
    fn test_parse_digit_button() {
        let mut input = "[5] cool beans";
        let button = digit_button(&mut input);
        assert_eq!(button, Ok(Button::Digit(5)));
        assert_eq!(input, " cool beans");
        let mut should_fail = "[5->6]";
        let button = digit_button(&mut should_fail);
        assert!(button.is_err());
    }

    #[test]
    fn test_parse_mul_button() {
        let mut input = "[*5] cool beans";
        let button = mul_button(&mut input);
        assert_eq!(button, Ok(Button::Mul(5)));
        assert_eq!(input, " cool beans");
        let mut should_fail = "[5->6]";
        let button = mul_button(&mut should_fail);
        assert!(button.is_err());
    }

    #[test]
    fn test_parse_backspace_button() {
        let mut input = "[bksp] cool beans";
        let button = backspace_button(&mut input);
        assert_eq!(button, Ok(Button::Backspace));
        assert_eq!(input, " cool beans");
    }

    #[test]
    fn test_parse_replace_button() {
        let mut input = "[1->2] cool beans";
        let button = replace_button(&mut input);
        assert_eq!(button, Ok(Button::Replace(1, 2)));
        assert_eq!(input, " cool beans");
        let mut input = "[1] cool beans";
        let button = replace_button(&mut input);
        assert!(button.is_err());
    }
}
