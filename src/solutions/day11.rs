use winnow::combinator::alt;
use winnow::combinator::opt;
use winnow::combinator::preceded;
use winnow::combinator::separated;
use winnow::combinator::seq;
use winnow::combinator::terminated;
use winnow::error::ContextError;

use crate::SolutionError;

use crate::parsing::*;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
struct ComputerState {
    acc: i64,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Operation {
    PlusAcc(i64),
    MinusAcc(i64),
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Condition {
    AccLT(i64),
    AccGT(i64),
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

// acc = acc + decimal or acc = decimal - acc
fn operation(inp: &mut &str) -> Result<Operation, ContextError> {
    let mut prefix = "acc = ";
    let plus = preceded("acc + ", signed_decimal).map(Operation::PlusAcc);
    let minus = terminated(signed_decimal, " - acc").map(Operation::MinusAcc);
    let _ = prefix.parse_next(inp)?;
    alt((plus, minus)).parse_next(inp)
}

// if acc < decimal or if acc > decimal
fn condition(inp: &mut &str) -> Result<Condition, ContextError> {
    let prefix = " if acc ";
    let lt = preceded("< ", signed_decimal).map(Condition::AccLT);
    let gt = preceded("> ", signed_decimal).map(Condition::AccGT);
    preceded(prefix, alt((lt, gt))).parse_next(inp)
}

fn instruction<'i>() -> impl Parser<'i, Instruction> {
    seq! {
      Instruction {
        operation: operation,
        condition: opt(condition)
      }
    }
}

fn input_parser<'i>() -> impl Parser<'i, Vec<Instruction>> {
    separated(1.., instruction(), "\n").trailing_eol()
}

fn eval(computer: ComputerState, instruction: &Instruction) -> ComputerState {
    let ComputerState { acc } = computer;
    let Instruction {
        operation,
        condition,
    } = instruction;
    let next = match operation {
        Operation::PlusAcc(x) => acc + x,
        Operation::MinusAcc(x) => x - acc,
    };

    if fulfills_condition(computer, condition) {
        ComputerState { acc: next }
    } else {
        computer
    }
}

fn fulfills_condition(computer: ComputerState, condition: &Option<Condition>) -> bool {
    let ComputerState { acc } = computer;
    match condition {
        None => true,
        Some(Condition::AccLT(x)) => acc < *x,
        Some(Condition::AccGT(x)) => acc > *x,
    }
}

fn run(computer: ComputerState, program: &[Instruction]) -> ComputerState {
    program.iter().fold(computer, eval)
}

pub(crate) fn part1(input: &str) -> Result<String, SolutionError> {
    let program = input_parser().parse_res(input)?;
    let init = ComputerState { acc: 2026 };
    let ComputerState { acc } = run(init, &program);
    Ok(acc.to_string())
}

pub(crate) fn part2(input: &str) -> Result<String, SolutionError> {
    Err("Not implemented yet".into())
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_parse_operation() {
        let valid_plus = "acc = acc + 15";
        let op = operation.parse(valid_plus);
        assert_eq!(op, Ok(Operation::PlusAcc(15)));

        let valid_plus_negative = "acc = acc + -15";
        let op = operation.parse(valid_plus_negative);
        assert_eq!(op, Ok(Operation::PlusAcc(-15)));

        let valid_minus = "acc = 123 - acc";
        let op = operation.parse(valid_minus);
        assert_eq!(op, Ok(Operation::MinusAcc(123)));

        let invalid = "acc = 15 + 51";
        let op = operation.parse(invalid);
        assert!(op.is_err(), "Expected op to be Err, was {:?}", op)
    }

    #[test]
    fn test_parse_condition() {
        let valid_lt = " if acc < 15";
        let cond = condition.parse(valid_lt);
        assert_eq!(cond, Ok(Condition::AccLT(15)));

        let lt_missing_leading_space = "if acc < 15";
        let cond = condition.parse(lt_missing_leading_space);
        assert!(cond.is_err(), "Expected condition to fail, was {:?}", cond);
    }

    #[test]
    fn test_parse_instruction() {
        let example = "acc = acc + 48 if acc < 460";
        let expected = Instruction {
            operation: Operation::PlusAcc(48),
            condition: Some(Condition::AccLT(460)),
        };
        let instr = instruction().parse(example);
        assert_eq!(instr, Ok(expected));

        let example_without_condition = "acc = 1538 - acc";
        let expected = Instruction {
            operation: Operation::MinusAcc(1538),
            condition: None,
        };
        let instr = instruction().parse(example_without_condition);
        assert_eq!(instr, Ok(expected));
    }
}
