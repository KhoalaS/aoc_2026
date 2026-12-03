use std::fs;

pub fn solution() -> Option<i32> {
    let content = fs::read_to_string("./inputs/day_03.txt").unwrap();
    let mut map: Vec<Vec<bool>> = vec![];

    for line in content.lines() {
        let mut trees: Vec<bool> = vec![];

        for c in line.chars() {
            let tree = match c {
                '.' => false,
                _ => true,
            };

            trees.push(tree);
        }
        map.push(trees);
    }

    let n = map.len();
    let m = map[0].len();
    let mut squares = 0;

    for i in 0..n {
        for j in 0..m {
            if !map[i][j] {
                continue;
            }

            for k in j + 1..m {
                if !map[i][k] {
                    continue;
                }

                let distance = k - j;
                if i + distance >= n || !map[i + distance][k] || !map[i + distance][j] {
                    continue;
                }

                squares += 1;
            }
        }
    }

    Some(squares)
}
