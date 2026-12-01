use std::collections::HashMap;
use std::{fs::read_to_string, io};
use std::time::Instant;

type Input = Vec<usize>;

const DAY: usize = 1;

fn parse(contents: String) -> Input {
    contents.lines()
        .map(|line| line.trim().parse().unwrap())
        .collect()
}

fn part1(input: &Input) -> usize {
    let mut apps = HashMap::new();

    for val in input {
        apps.entry(*val)
            .and_modify(|appears| *appears += 1)
            .or_insert(1);
    }

    let mut apps: Vec<(usize, usize)> = apps.into_iter().collect();
    apps.sort_by_key(|(_,appears)| *appears);
    apps.into_iter().rev().take(3).map(|(id,_)| id).reduce(|acc, e| acc * e).unwrap()
}

fn part2(input: &Input) -> usize {
    let mut apps = HashMap::new();

    for val in input {
        apps.entry(*val)
            .and_modify(|appears| *appears += 1)
            .or_insert(1);
    }

    let mut apps: Vec<(usize, usize)> = apps.into_iter().collect();
    apps.sort_by_key(|(_,appears)| *appears);
    apps.into_iter().take(3).map(|(id,_)| id).reduce(|acc, e| acc * e).unwrap()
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
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

        let input = parse(contents.to_string());

        let res = part1(&input);

        assert_eq!(res, 186276);
    }
}
