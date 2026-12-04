use std::{fs::read_to_string, io};
use std::time::Instant;

use crate::matrix::Matrix;

type Input = Matrix<char>;

const DAY: usize = 3;

fn parse(contents: String) -> Input {
    let cols = contents.find('\n').unwrap();
    let m = contents.replace("\n", "").chars()
        // .map(|c| matches!(c, '#'))
        .collect();
    Matrix::from_vec(m, cols)
}

fn part1(input: &Input) -> i32 {
    let mut res = 0;
    for r in 0..input.rows() - 1 {
        for c in 0..input.cols() - 1 {
            if let Some('#') = input.get(r, c) {
                for len in 1..(input.rows()-r).min(input.cols()-c) {
                    if let Some('#') = input.get(r+len,c) 
                    && let Some('#') = input.get(r,c+len)
                    && let Some('#') = input.get(r+len,c+len) {
                        res += 1;
                    }
                }
            }
        }
    }
    res
}

fn part2(input: &Input) -> i32 {
    let mut res = 0;
    for r in 0..input.rows() - 1 {
        for c in 0..input.cols() - 1 {
            for len in 1..(input.rows()-r).min(input.cols()-c) {
                for rotation in 0..len {
                    // let mut disp = input.clone();
                    // disp.get_mut(r, c+rotation).map(|v| *v='o');
                    // disp.get_mut(r+len-rotation,c).map(|v| *v='o');
                    // disp.get_mut(r+rotation,c+len).map(|v| *v='o');
                    // disp.get_mut(r+len,c+len-rotation).map(|v| *v='o');
                    // println!("{}", disp);
                    if let Some('#') = input.get(r, c+rotation)
                    && let Some('#') = input.get(r+len-rotation,c) 
                    && let Some('#') = input.get(r+rotation,c+len)
                    && let Some('#') = input.get(r+len,c+len-rotation) {
                        res += 1;
                    }
                }
            }
        }
    }
    res
}

pub fn answer() -> Result<(), io::Error>{
    let contents = read_to_string(format!("inputs/day{:02}", DAY))?;
    
    let input = parse(contents);
    
    println!("Part1:");
    let now = Instant::now();
    let part1_res = part1(&input);
    let elapsed = now.elapsed();
    println!("result = {part1_res}");
    println!("Time taken: {:.2?}", elapsed);

    println!("Part2:");
    let now = Instant::now();
    let part2_res = part2(&input);
    let elapsed = now.elapsed();
    println!("result = {part2_res:?}");
    println!("Time taken: {:.2?}", elapsed);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let contents = "\
#.#.#
.....
#.#.#
.....
#.#.#";

        let input = parse(contents.to_string());

        let res = part1(&input);

        assert_eq!(res, 5);
    }

    #[test]
    fn test_part2() {
        let contents = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

        let input = parse(contents.to_string());

        let res = part2(&input);

        assert_eq!(res, 6);
    }
}
