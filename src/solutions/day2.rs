use crate::SolutionError;

pub(crate) fn part1(input: &str) -> Result<String, SolutionError> {
    let waypoints = parse_input(input)?;
    Ok(distance_traveled(&waypoints).to_string())
}

pub(crate) fn part2(input: &str) -> Result<String, SolutionError> {
    let mut waypoints = parse_input(input)?;
    rearrange_waypoints(&mut waypoints);
    Ok(distance_traveled(&waypoints).to_string())
}

fn parse_input(input: &str) -> Result<Vec<Waypoint>, SolutionError> {
    input.trim().chars().map(into_waypoint).collect()
}

const COLORS: &str = "roygbv";
const RED: Waypoint = 0;
type Waypoint = usize;

fn into_waypoint(c: char) -> Result<Waypoint, SolutionError> {
    match COLORS.find(c) {
        Some(i) => Ok(i),
        None => Err("Invalid color {c}".into()),
    }
}

fn distance(from: Waypoint, to: Waypoint) -> usize {
    if from == to {
        COLORS.len()
    } else if from < to {
        to - from
    } else {
        COLORS.len() - (from - to)
    }
}

fn distance_traveled(waypoints: &[Waypoint]) -> usize {
    let mut pos = RED;
    let mut distance_traveled = 0;
    for waypoint in waypoints {
        distance_traveled += distance(pos, *waypoint);
        pos = *waypoint;
    }
    distance_traveled
}

// max distance order: r -> v -> b -> g -> y -> o
// reverse order, except for reds that go at the front
fn max_dist_cmp(one: Waypoint, other: Waypoint) -> std::cmp::Ordering {
    if one == other {
        std::cmp::Ordering::Equal
    } else if one == RED {
        std::cmp::Ordering::Less
    } else if other == RED {
        std::cmp::Ordering::Greater
    } else {
        // Reverse order for all other colors
        other.cmp(&one)
    }
}

fn rearrange_waypoints(waypoints: &mut [Waypoint]) {
    waypoints.sort_by(|one, other| max_dist_cmp(*one, *other));
}
