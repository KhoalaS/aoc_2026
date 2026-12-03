use std::fs;

fn rotate(vector: (i32, i32)) -> (i32, i32) {
    let (x, y) = vector;
    (y, x * -1)
}

fn create_map(content: String) -> Vec<Vec<bool>> {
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

    map
}

pub fn solution() -> Option<i32> {
    let content = fs::read_to_string("./inputs/day_03.txt").unwrap();
    let map = create_map(content);

    let n = map.len();
    let m = map[0].len();
    let mut squares = 0;

    for i in 0..n {
        for j in 0..m {
            if !map[i][j] {
                continue;
            }

            // look for any tree to the right of me, on any row
            for k in i..n {
                'a: for l in j + 1..m {
                    if !map[k][l] {
                        continue;
                    }

                    let mut distance_vector: (i32, i32) = ((k - i) as i32, (l - j) as i32);
                    let mut candidate = (k as i32, l as i32);

                    // check the next two rotations
                    for _ in 0..2 {
                        distance_vector = rotate(distance_vector);

                        candidate.0 += distance_vector.0;
                        candidate.1 += distance_vector.1;

                        if candidate.0 < 0
                            || candidate.0 >= n as i32
                            || candidate.1 < 0
                            || candidate.1 >= m as i32
                            || !map[candidate.0 as usize][candidate.1 as usize]
                        {
                            continue 'a;
                        }
                    }

                    // found the square
                    squares += 1;
                }
            }
        }
    }

    Some(squares)
}
