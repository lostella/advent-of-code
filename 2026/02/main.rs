use std::env;
use std::fs;

fn to_int(c: char) -> u8 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => 6,
    }
}

fn distance(from: u8, to: u8) -> i8 {
    let d = (to as i8 - from as i8).rem_euclid(6);
    if d == 0 {
        6
    } else {
        d
    }
}

fn main() {
    let path = env::current_exe()
        .expect("Error while getting executable path")
        .parent()
        .expect("Error while getting parent path")
        .join("input");

    let content = fs::read_to_string(path).expect("Error while reading file");
    let program = content.lines().next().expect("No lines in file");
    let instructions = program.chars().map(to_int).collect::<Vec<_>>();
    let mut position = 0;
    let mut total_distance: i64 = 0;
    for instr in &instructions {
        total_distance += distance(position, *instr) as i64;
        position = *instr;
    }
    println!("{total_distance}");

    let mut counts: [u64; 6] = [0, 0, 0, 0, 0, 0];
    for instr in &instructions {
        counts[*instr as usize] += 1;
    }
    position = 0;
    total_distance = 0;
    for instr in [0, 5, 4, 3, 2, 1] {
        for _ in 0..counts[instr] {
            total_distance += distance(position, instr as u8) as i64;
            position = instr as u8;
        }
    }
    println!("{total_distance}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_distance() {
        assert_eq!(distance(0, 0), 6);
        assert_eq!(distance(2, 4), 2);
        assert_eq!(distance(2, 2), 6);
        assert_eq!(distance(2, 1), 5);
        assert_eq!(distance(2, 0), 4);
    }
}
