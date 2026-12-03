pub struct Grid {
    pub rows: Vec<Vec<char>>,
    pub width: usize,
    pub height: usize,
}

impl Grid {
    pub fn new(input: &str) -> Self {
        let rows: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
        let height = rows.len();
        let width = rows.first().map_or(0, |row| row.len());

        Self {
            rows,
            width,
            height,
        }
    }

    pub fn get(&self, x: usize, y: usize) -> Option<char> {
        self.rows.get(y).and_then(|row| row.get(x)).copied()
    }

    pub fn find_squares(&self, x: usize, y: usize) -> i32 {
        let mut square_count = 0;

        let mut side_length = 1;
        while x + side_length <= self.width {
            if self.check_square(x, y, side_length) {
                square_count += 1;
            }
            side_length += 1;
        }

        square_count
    }

    pub fn find_rotated_squares(&self, x: usize, y: usize) -> i32 {
        let mut square_count = 0;

        let mut side_length = 1;
        while x + side_length <= self.width || y + side_length <= self.height {
            for i in 0..side_length {
                if self.check_rotated_square(x, y, side_length, i) {
                    square_count += 1;
                }
            }
            side_length += 1;
        }

        square_count
    }

    fn check_rotated_square(&self, x: usize, y: usize, side_length: usize, phase: usize) -> bool {
        let ba = x
            .checked_add(side_length)
            .and_then(|v| v.checked_sub(phase));
        let bb = y.checked_add(phase);

        let da = x.checked_sub(phase);
        let db = y
            .checked_add(side_length)
            .and_then(|v| v.checked_sub(phase));

        let ca = x
            .checked_add(side_length)
            .and_then(|v| v.checked_sub(phase * 2));
        let cb = y.checked_add(side_length);

        matches!(
            (
                ba.zip(bb).and_then(|(bx, by)| self.get(bx, by)),
                // D
                da.zip(db).and_then(|(dx, dy)| self.get(dx, dy)),
                // C
                ca.zip(cb).and_then(|(cx, cy)| self.get(cx, cy)),
            ),
            (Some('#'), Some('#'), Some('#'))
        )
    }

    fn check_square(&self, x: usize, y: usize, side_length: usize) -> bool {
        matches!(
            (
                // B
                self.get(x + side_length, y),
                // D
                self.get(x, y + side_length),
                // C
                self.get(x + side_length, y + side_length),
            ),
            (Some('#'), Some('#'), Some('#'))
        )
    }
}

impl From<&str> for Grid {
    fn from(input: &str) -> Self {
        Self::new(input)
    }
}

pub(crate) fn run(input: &str) -> (String, String) {
    (part1(input).to_string(), part2(input).to_string())
}

fn part1(input: &str) -> i32 {
    let grid = Grid::new(input);

    let mut square_count = 0;
    for j in 0..grid.height {
        for i in 0..grid.width {
            match grid.get(i, j) {
                Some('#') => square_count += grid.find_squares(i, j),
                Some(_) => continue,
                None => continue,
            }
        }
    }

    square_count
}

fn part2(input: &str) -> i32 {
    let grid = Grid::new(input);

    let mut square_count = 0;
    for j in 0..grid.height {
        for i in 0..grid.width {
            match grid.get(i, j) {
                Some('#') => square_count += grid.find_rotated_squares(i, j),
                Some(_) => continue,
                None => continue,
            }
        }
    }

    square_count
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = include_str!("../testdata/day3.txt");

    #[test]
    fn part1_on_sample() {
        assert_eq!(run(TEST_INPUT).0, "91");
    }

    #[test]
    fn part2_on_sample() {
        assert_eq!(run(TEST_INPUT).1, "196");
    }
}
