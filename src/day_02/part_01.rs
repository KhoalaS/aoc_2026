use std::{collections::HashMap, fs, hash::Hash};

struct WaypointStateMachine {
    current: char,
}

impl WaypointStateMachine {
    fn go_to(&mut self, dest: char) -> i32 {
        let mut steps = 0;
        loop {
            match self.current {
                'r' => self.current = 'o',
                'o' => self.current = 'y',
                'y' => self.current = 'g',
                'g' => self.current = 'b',
                'b' => self.current = 'v',
                'v' => self.current = 'r',
                _ => panic!(),
            };
            steps += 1;

            if self.current == dest {
                return steps;
            }
        }
    }
}

pub fn solution() -> Option<i32> {
    let mut state_machine = WaypointStateMachine { current: 'r' };

    match fs::read_to_string("./inputs/day_02.txt") {
        Ok(content) => {
            let mut distance = 0;

            for next in content.chars() {
                distance += state_machine.go_to(next);
            }

            return Option::Some(distance);
        }
        _ => None,
    }
}
