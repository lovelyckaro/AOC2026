use clap::Parser;
use std::{collections::HashMap, error::Error, fmt::Display, fs, io};

mod parsing;
mod santalib;
mod solutions;

use solutions::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, clap::ValueEnum)]
enum Part {
    #[value(name = "1")]
    One,
    #[value(name = "2")]
    Two,
}

impl Display for Part {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Part::One => write!(f, "1"),
            Part::Two => write!(f, "2"),
        }
    }
}

type Day = String;

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
enum Input {
    #[value(name = "stdin")]
    Stdin,
    #[value(name = "file")]
    File,
}

#[derive(Debug, Parser)]
#[command(
    version,
    about = "Run a solution for a given day and part of Advent of Code 2026"
)]
struct Args {
    #[arg(
    value_parser = [
      "day1", "day2", "day3", "day4",
      "day5", "day6", "day7", "day8",
      "day9", "day10", "day11", "day12"]
  )]
    day: Day,
    #[arg(
    long,
    value_delimiter = ',',
    value_enum,
    default_values = ["1", "2"]
  )]
    part: Vec<Part>,
    #[arg(long, value_enum, default_value = "file")]
    input: Input,
}

type SolutionError = Box<dyn Error + Send + Sync + 'static>;
type Solution = fn(&str) -> Result<String, SolutionError>;

type SolutionRegistry = HashMap<(&'static str, Part), Solution>;

fn get_solutions() -> SolutionRegistry {
    HashMap::from([
        (("day1", Part::One), day1::part1 as Solution),
        (("day1", Part::Two), day1::part2 as Solution),
        (("day2", Part::One), day2::part1 as Solution),
        (("day2", Part::Two), day2::part2 as Solution),
        (("day3", Part::One), day3::part1 as Solution),
        (("day3", Part::Two), day3::part2 as Solution),
        (("day4", Part::One), day4::part1 as Solution),
        (("day4", Part::Two), day4::part2 as Solution),
        (("day5", Part::One), day5::part1 as Solution),
        (("day5", Part::Two), day5::part2 as Solution),
        (("day6", Part::One), day6::part1 as Solution),
        (("day6", Part::Two), day6::part2 as Solution),
        (("day11", Part::One), day11::part1 as Solution),
    ])
}

fn get_solution(solutions: &SolutionRegistry, day: &str, part: Part) -> Option<Solution> {
    solutions.get(&(day, part)).copied()
}

fn read_input(args: &Args) -> Result<String, SolutionError> {
    match args.input {
        Input::Stdin => {
            let str = read_input_from_stdin()?;
            Ok(str)
        }
        Input::File => {
            let str = read_input_from_file(&args.day)?;
            Ok(str)
        }
    }
}

fn read_input_from_file(day: &str) -> Result<String, SolutionError> {
    let filename = format!("input/{}.txt", day);
    let str = fs::read_to_string(filename)?;
    Ok(str)
}

fn read_input_from_stdin() -> Result<String, SolutionError> {
    let stdin = io::stdin();
    let str = io::read_to_string(stdin)?;
    Ok(str)
}

fn main() {
    let args = Args::parse();
    let solutions = get_solutions();
    let day = &args.day;
    let input = read_input(&args).unwrap();

    for part in args.part {
        match get_solution(&solutions, &args.day, part) {
            Some(solution) => match solution(&input) {
                Ok(result) => {
                    println!("Day {day} part {part} result: {result}");
                }
                Err(e) => {
                    eprintln!("Error running solution for day {day} part {part}: {e}");
                }
            },
            None => {
                eprintln!("Day {day} part {part} is unsolved.")
            }
        }
    }
}
