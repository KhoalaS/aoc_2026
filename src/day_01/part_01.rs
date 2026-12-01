use std::collections::HashMap;
use std::fs;

use crate::day_01::part_01::Part::{One, Two};

pub enum Part {
    One,
    Two,
}

pub fn solution(part: Part) -> Option<i32> {
    let mut count: HashMap<&str, i32> = HashMap::new();

    match fs::read_to_string("./inputs/day_01.txt") {
        Ok(content) => {
            for line in content.lines() {
                count.entry(line).and_modify(|c| *c += 1).or_insert(1);
            }

            let mut entries: Vec<(&str, i32)> = count.drain().map(|(k, v)| (k, v)).collect();
            entries.sort_by(|a, b| match part {
                One => a.1.cmp(&b.1),
                Two => b.1.cmp(&a.1),
            });

            let most_common = entries.last_chunk::<3>()?;
            let result = most_common.iter().fold(1, |acc, (key, _)| {
                let key_int: i32 = key.parse().unwrap();
                key_int * acc
            });

            return Option::Some(result);
        }
        _ => Option::None,
    }
}
