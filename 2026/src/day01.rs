use std::collections::HashMap;

pub(crate) fn run(input: &str) -> (String, String) {
    let mut id_popularity: HashMap<i32, i32> = HashMap::new();
    for line in input.lines() {
        let id: i32 = match line.parse() {
            Ok(num) => num,
            Err(error) => panic!("Failed to parse ID: {error:?}"),
        };
        *id_popularity.entry(id).or_insert(0) += 1;
    }

    (
        part1(&id_popularity).to_string(),
        part2(&id_popularity).to_string(),
    )
}

fn part1(id_popularity: &HashMap<i32, i32>) -> i32 {
    let mut podium_keys = (0, 1, 2);
    let mut podium_vals = (0, 0, 0);
    for (&key, &val) in id_popularity {
        if val > podium_vals.0 {
            podium_keys = (key, podium_keys.0, podium_keys.1);
            podium_vals = (val, podium_vals.0, podium_vals.1);
            continue;
        }
        if val > podium_vals.1 {
            podium_keys = (podium_keys.0, key, podium_keys.1);
            podium_vals = (podium_vals.0, val, podium_vals.1);
            continue;
        }
        if val > podium_vals.2 {
            podium_keys = (podium_keys.0, podium_keys.1, key);
            podium_vals = (podium_vals.0, podium_vals.1, val);
        }
    }

    podium_keys.0 * podium_keys.1 * podium_keys.2
}

fn part2(id_popularity: &HashMap<i32, i32>) -> i32 {
    let mut podium_keys = (0, 1, 2);
    let mut podium_vals: (i32, i32, i32) = (i32::MAX, i32::MAX, i32::MAX);
    for (&key, &val) in id_popularity {
        if val < podium_vals.0 {
            podium_keys = (key, podium_keys.0, podium_keys.1);
            podium_vals = (val, podium_vals.0, podium_vals.1);
            continue;
        }
        if val < podium_vals.1 {
            podium_keys = (podium_keys.0, key, podium_keys.1);
            podium_vals = (podium_vals.0, val, podium_vals.1);
            continue;
        }
        if val < podium_vals.2 {
            podium_keys = (podium_keys.0, podium_keys.1, key);
            podium_vals = (podium_vals.0, podium_vals.1, val);
        }
    }

    podium_keys.0 * podium_keys.1 * podium_keys.2
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = include_str!("../testdata/day1.txt");

    #[test]
    fn part1_on_sample() {
        assert_eq!(run(TEST_INPUT).0, "186276");
    }

    #[test]
    fn part2_on_sample() {
        assert_eq!(run(TEST_INPUT).1, "193050");
    }
}
