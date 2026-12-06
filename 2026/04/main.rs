use std::env;
use std::fs;

fn check_pattern_of_length(seq: &[char], length: usize) -> bool {
    let mut pattern: Vec<char> = seq[..length].into();
    let mut idx: usize = 0;
    while idx < seq.len() {
        for offset in 0..length {
            if idx + offset >= seq.len() {
                break;
            }
            if pattern[offset] == '?' {
                pattern[offset] = seq[idx + offset]
            } else if seq[idx + offset] != '?' && pattern[offset] != seq[idx + offset] {
                return false;
            }
        }
        idx += length;
    }
    return true;
}

fn main() {
    let path = env::current_exe()
        .expect("Error while getting executable path")
        .parent()
        .expect("Error while getting parent path")
        .join("input");

    let content = fs::read_to_string(path).expect("Error while reading file");

    let mut tot_instr = 0;
    for line in content.lines() {
        let chars = line.chars().collect::<Vec<_>>();
        let mut num_instr = 0;
        for length in 1..=line.len() {
            if check_pattern_of_length(&chars, length) {
                num_instr = length;
                break;
            }
        }
        tot_instr += num_instr;
    }

    println!("{tot_instr}");

    let mut full_barcode = String::new();
    for line in content.lines() {
        full_barcode.push_str(line)
    }
    let chars = full_barcode.chars().collect::<Vec<_>>();
    for length in 1..=full_barcode.len() {
        if check_pattern_of_length(&chars, length) {
            println!("{length}");
            break;
        }
    }
}
