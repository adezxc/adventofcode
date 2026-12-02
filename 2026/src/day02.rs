#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LocationIndex {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

pub fn calculate_distance(
    current_location: LocationIndex,
    destination: LocationIndex,
) -> (u8, LocationIndex) {
    if current_location < destination {
        ((destination as u8) - (current_location as u8), destination)
    } else if current_location > destination {
        (6 - current_location as u8 + destination as u8, destination)
    } else {
        (6, destination)
    }
}

pub fn get_index_from_letter(letter: &char) -> Option<LocationIndex> {
    match letter {
        'r' => Some(LocationIndex::Red),
        'o' => Some(LocationIndex::Orange),
        'y' => Some(LocationIndex::Yellow),
        'g' => Some(LocationIndex::Green),
        'b' => Some(LocationIndex::Blue),
        'v' => Some(LocationIndex::Violet),
        _ => None,
    }
}

pub(crate) fn run(input: &str) -> (String, String) {
    (
        part1(input.trim()).to_string(),
        part2(input.trim()).to_string(),
    )
}

fn part1(input: &str) -> u32 {
    let mut curr_pos = LocationIndex::Red;
    let mut total_distance: u32 = 0;
    for waypoint in input.chars() {
        let color = get_index_from_letter(&waypoint);

        let distance = match color {
            Some(color) => calculate_distance(curr_pos, color),
            None => panic!("unexpected error "),
        };

        total_distance += distance.0 as u32;
        curr_pos = distance.1
    }
    total_distance
}

fn rank(c: char) -> u32 {
    match c {
        'r' => 6,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => 0,
    }
}

fn part2(input: &str) -> u32 {
    let mut chars: Vec<char> = input.chars().collect();
    chars.sort_by_key(|k| rank(*k));
    let input: String = chars.into_iter().rev().collect();
    let length = input.len();
    println!("{length}");
    part1(&input)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = include_str!("../testdata/day2.txt");

    #[test]
    fn part1_on_sample() {
        let lines: Vec<&str> = TEST_INPUT.split("\n").collect();

        assert_eq!(run(lines[0]).0, "11");
        assert_eq!(run(lines[1]).0, "30");
        assert_eq!(run(lines[2]).0, "35");
    }

    #[test]
    fn part2_on_sample() {
        let lines: Vec<&str> = TEST_INPUT.split("\n").collect();

        assert_eq!(run(lines[0]).1, "0");
        assert_eq!(run(lines[1]).1, "0");
        assert_eq!(run(lines[2]).1, "0");
    }
}
