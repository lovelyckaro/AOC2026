use std::collections::HashSet;

use crate::SolutionError;

type Point = (isize, isize);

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
            let corner3 = (corner1.0, corner2.1);
            let corner4 = (corner2.0, corner1.1);
            if points.contains(&corner3) && points.contains(&corner4) {
                count += 1;
            }
        }
    }
    count / 4
}

fn valid_corners(corner1: &Point, corner2: &Point) -> bool {
    let col_length = (corner1.0 - corner2.0).abs();
    let row_length = (corner1.1 - corner2.1).abs();
    let like_sides = col_length == row_length;
    let not_same = corner1 != corner2;
    like_sides && not_same
}

fn count_squares_2(points: &HashSet<Point>) -> usize {
    let mut squares = 0;
    // corner 1 is top left corner, corner 2 is next corner clockwise
    for corner1 in points {
        for corner2 in points {
            if corner2.0 < corner1.0 || corner2.1 <= corner1.1 || corner2 == corner1 {
                continue;
            }
            let col_diff = corner2.0 - corner1.0;
            let row_diff = corner2.1 - corner1.1;
            let corner3 = (corner1.0 + row_diff, corner1.1 - col_diff);
            let corner4 = (corner3.0 + col_diff, corner3.1 + row_diff);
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
                .map(move |(col, _)| (col as isize, row as isize))
        })
        .collect()
}
