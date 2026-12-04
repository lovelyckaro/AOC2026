use crate::SolutionError;

pub(crate) fn part1(input: &str) -> Result<String, SolutionError> {
    let barcodes = parse_input(input)?;
    let total: usize = barcodes.iter().map(shortest).sum();
    Ok(total.to_string())
}

pub(crate) fn part2(input: &str) -> Result<String, SolutionError> {
    let barcode: BarCode = parse_input(input)?.into_iter().flatten().collect();
    let shortest = shortest(&barcode);
    Ok(shortest.to_string())
}

type BarCode = Vec<Color>;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[rustfmt::skip]
enum Color {
    Red      = 0b1,
    Orange   = 0b10,
    Yellow   = 0b100,
    Green    = 0b1000,
    Blue     = 0b10000,
    Violet   = 0b100000,
    Wildcard = 0b111111,
}

fn parse_input(input: &str) -> Result<Vec<BarCode>, SolutionError> {
    input.lines().map(parse_barcode).collect()
}

fn parse_barcode(barcode: &str) -> Result<BarCode, SolutionError> {
    barcode
        .chars()
        .map(parse_barcode_char)
        .collect::<Result<_, _>>()
}

fn parse_barcode_char(c: char) -> Result<Color, SolutionError> {
    match c {
        '?' => Ok(Color::Wildcard),
        'r' => Ok(Color::Red),
        'o' => Ok(Color::Orange),
        'y' => Ok(Color::Yellow),
        'g' => Ok(Color::Green),
        'b' => Ok(Color::Blue),
        'v' => Ok(Color::Violet),
        _ => Err(format!("Invalid color character: {c}").into()),
    }
}

fn shortest(barcode: &BarCode) -> usize {
    for size in 1..=barcode.len() {
        if subcode_prints(barcode, size) {
            return size;
        }
    }
    barcode.len()
}

fn subcode_prints(barcode: &BarCode, size: usize) -> bool {
    // Each color is a byte, bitwise and between the colors of the barcode and the subcode should be non-zero for each color in the subcode
    let mut acc = vec![u8::MAX; size];
    for chunk in barcode.chunks(size) {
        for (i, color) in chunk.iter().enumerate() {
            acc[i] &= *color as u8;
        }
    }
    acc.iter().all(|&x| x != 0)
}
