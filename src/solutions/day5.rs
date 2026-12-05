use crate::parsing::*;
use std::collections::{HashSet, VecDeque};
use winnow::{
    Result,
    combinator::{alt, delimited, preceded, separated},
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

fn brackets<'i, O>(inner: impl Parser<'i, O>) -> impl Parser<'i, O> {
    delimited('[', inner, ']')
}

fn digit_button<'i>() -> impl Parser<'i, Button> {
    brackets(decimal()).map(Button::Digit)
}

fn mul_button<'i>() -> impl Parser<'i, Button> {
    let mul = preceded('*', decimal());
    brackets(mul).map(Button::Mul)
}

fn div_button<'i>() -> impl Parser<'i, Button> {
    let div = preceded('/', decimal());
    brackets(div).map(Button::Div)
}

fn oct_button<'i>() -> impl Parser<'i, Button> {
    brackets("oct").value(Button::Oct)
}

fn replace_button<'i>() -> impl Parser<'i, Button> {
    brackets((decimal(), preceded("->", decimal()))).map(|(d, r)| Button::Replace(d, r))
}

fn backspace_button<'i>() -> impl Parser<'i, Button> {
    brackets("bksp").value(Button::Backspace)
}

fn button<'i>() -> impl Parser<'i, Button> {
    alt((
        digit_button(),
        mul_button(),
        div_button(),
        replace_button(),
        oct_button(),
        backspace_button(),
    ))
}

fn parse_input(input: &str) -> Result<HashSet<Button>, SolutionError> {
    separated(1.., button(), " ").trailing_eol().parse_res(input)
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
        Button::Replace(digit, replacement) => replace(val, *digit, *replacement),
        Button::Oct => format!("{:o}", val).parse().unwrap_or(0),
        Button::Backspace => val / 10,
    }
}

fn replace(val: usize, digit: usize, replacement: usize) -> usize {
    let digit = char::from_digit(digit as u32, 10).unwrap();
    let replacement = char::from_digit(replacement as u32, 10).unwrap();
    let val_str = val.to_string();
    val_str
        .replace(digit, &replacement.to_string())
        .parse()
        .unwrap_or(0)
}
