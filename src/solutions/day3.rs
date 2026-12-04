use num_complex::Complex;
use std::collections::HashSet;

use crate::SolutionError;

type Point = Complex<isize>;

pub(crate) fn part1(input: &str) -> Result<String, SolutionError> {
    let points = parse_input(input);
    let square_count = count_squares(&points);
    Ok(square_count.to_string())
}

pub(crate) fn part2(input: &str) -> Result<String, SolutionError> {
    let points = parse_input(input);
    let square_count = count_squares_2(&points);
    Ok(square_count.to_string())
}

fn count_squares(points: &HashSet<Point>) -> usize {
    let mut count = 0;
    // corner 1 is any corner, corner 2 is opposite diagonally
    for corner1 in points {
        for corner2 in points {
            if !valid_corners(corner1, corner2) {
                continue;
            }
            let corner3 = Complex::new(corner1.re, corner2.im);
            let corner4 = Complex::new(corner2.re, corner1.im);
            if points.contains(&corner3) && points.contains(&corner4) {
                count += 1;
            }
        }
    }
    count / 4
}

fn valid_corners(corner1: &Point, corner2: &Point) -> bool {
    let col_length = (corner2.re - corner1.re).abs();
    let row_length = (corner2.im - corner1.im).abs();
    let like_sides = col_length == row_length;
    let not_same = corner1 != corner2;
    like_sides && not_same
}

fn count_squares_2(points: &HashSet<Point>) -> usize {
    let mut squares = 0;
    // corner 1 is top left corner, corner 2 is next corner clockwise
    for corner1 in points {
        for corner2 in points {
            if corner2.re < corner1.re || corner2.im <= corner1.im || corner2 == corner1 {
                continue;
            }
            let diff = corner2 - corner1;
            let diff_rotated = diff * Complex::i();
            let corner3 = corner1 + diff_rotated;
            let corner4 = corner2 + diff_rotated;
            if points.contains(&corner3) && points.contains(&corner4) {
                squares += 1;
            }
        }
    }
    squares
}

fn parse_input(input: &str) -> HashSet<Point> {
    input
        .lines()
        .enumerate()
        .flat_map(|(row, line_text)| {
            line_text
                .chars()
                .enumerate()
                .filter(|(_, char)| *char == '#')
                .map(move |(col, _)| Complex::new(col as isize, row as isize))
        })
        .collect()
}
