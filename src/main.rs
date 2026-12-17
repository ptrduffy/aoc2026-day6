use std::{env, fs};

use day6::*;

fn main() {
    let args: Vec<String> = env::args().collect();
    // dbg!(&args);

    let file_path = &args[1];    
    let input = fs::read_to_string(file_path)
        .expect("Failed to read file.");
    let lines = input.lines().collect();

    let grid = parse(lines);

    //dbg!(&grid);

    let result = solve2(grid);

    println!("Part 2 result is: {:?}", result);

}
