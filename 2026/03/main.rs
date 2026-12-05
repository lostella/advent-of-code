use std::env;
use std::fs;

fn main() {
    let path = env::current_exe()
        .expect("Error while getting executable path")
        .parent()
        .expect("Error while getting parent path")
        .join("input");

    let content = fs::read_to_string(path).expect("Error while reading file");

    let mut rows = vec![];

    for line in content.lines() {
        let mut row = vec![];
        for (pos, c) in line.chars().enumerate() {
            if c == '#' {
                row.push(pos)
            }
        }
        rows.push(row)
    }

    let mut total_squares = 0;
    for r in 0..rows.len() - 1 {
        if rows[r].is_empty() {
            continue;
        }
        for idx1 in 0..(rows[r].len() - 1) {
            let c1 = rows[r][idx1];
            for idx2 in (idx1 + 1)..rows[r].len() {
                let c2 = rows[r][idx2];
                let d = c2 - c1;
                if r + d >= rows.len() {
                    continue;
                }
                if rows[r + d].contains(&c1) && rows[r + d].contains(&c2) {
                    total_squares += 1
                }
            }
        }
    }
    println!("{total_squares}");

    let mut total_squares = 0;
    for r1 in 0..rows.len() - 1 {
        if rows[r1].is_empty() {
            continue;
        }
        for idx1 in 0..rows[r1].len() {
            let c1 = rows[r1][idx1];
            for r2 in r1..rows.len() {
                for idx2 in 0..rows[r2].len() {
                    let c2 = rows[r2][idx2];
                    let vd = r2 - r1;
                    if c1 >= c2 {
                        continue;
                    }
                    let hd = c2 - c1;
                    let r3 = r2 + hd;
                    if c2 < vd || r3 >= rows.len() {
                        continue;
                    }
                    let c3 = c2 - vd;
                    if r3 < vd {
                        continue;
                    }
                    let r4 = r3 - vd;
                    if c3 < hd {
                        continue;
                    }
                    let c4 = c3 - hd;
                    if rows[r3].contains(&c3) && rows[r4].contains(&c4) {
                        total_squares += 1;
                    }
                }
            }
        }
    }
    println!("{total_squares}");
}
