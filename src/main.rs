mod day_01;

use crate::day_01::part_01::{Part, solution};

fn main() {
    let mut sol = solution(Part::One);
    println!("{sol:?}");
    sol = solution(Part::Two);
    println!("{sol:?}");
}
