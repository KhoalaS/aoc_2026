use std::{collections::HashMap, fs, hash::Hash, path::absolute};

fn maximize(input: &mut HashMap<char, i32>) -> i32 {
    let mut steps = 0;
    let mut start = 0;
    let mut index = 0;

    'a: while !input.is_empty() {
        let next: char = match index {
            0 => 'r',
            1 => 'o',
            2 => 'y',
            3 => 'g',
            4 => 'b',
            5 => 'v',
            _ => panic!(),
        };

        if input.contains_key(&next) {
            let distance: i32 = if start < index {
                index - start
            } else {
                6 - (start - index).abs()
            };

            steps += distance.abs();

            if let Some(v) = input.get(&next) {
                if *v == 1 {
                    input.remove(&next);
                } else {
                    input.entry(next).and_modify(|v| *v -= 1);
                }
            }

            start = index;
        } else {
            if index == 0 {
                index = 5;
            } else {
                index -= 1;
            }
        }
    }

    return steps;
}

pub fn solution() -> Option<i32> {
    match fs::read_to_string("./inputs/day_02.txt") {
        Ok(content) => {
            let mut m: HashMap<char, i32> = HashMap::new();
            for waypoint in content.chars() {
                m.entry(waypoint).and_modify(|v| *v += 1).or_insert(1);
            }

            return Option::Some(maximize(&mut m));
        }
        _ => None,
    }
}
