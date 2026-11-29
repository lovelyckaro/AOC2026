use clap::Parser;

type Part = u8;
type Day = String;

#[derive(Debug, Parser)]
#[command(version, about = "Run a solution for a given day and part of Advent of Code 2026")]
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
    value_parser = clap::value_parser!(u8).range(1..=2),
    default_values = ["1", "2"]
  )]
  part: Vec<Part>,
}

fn main() {
    let args = Args::parse();
    println!("{args:?}");
}
