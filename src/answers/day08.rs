use std::collections::HashMap;
use std::{fs::read_to_string, io};
use std::time::Instant;

type Input = PassPasswordWordChallenge;

#[derive(Debug, Clone)]
struct PassPasswordWordChallenge {
    seed: String,
    start: usize,
    len: usize,
}

// fn triangular_number(n: usize) -> usize {
//     (n*(n+1)) / 2
// }

type Cache = HashMap<usize, char>;
impl PassPasswordWordChallenge {
    // Min n : T_n > pos
    // n = step number
    // T_n = n^2+n / 2 = pos
    // => n^2 + n - 2*pos = 0
    // => n1,n2 = (-1 +-sqrt(1 + 8*pos)) / 2
    // (n has to be positive)=> n1 = (sqrt(1 + 8*pos)-1) / 2
    fn calculate_seed_letter(&self, pos: usize, cache: &mut Cache) -> char {
        if let Some(c) = cache.get(&pos) {
            return *c;
        }

        let res = if pos < self.seed.len() {
            self.seed.chars().nth(pos).unwrap()
        } else {
            let diff = pos - self.seed.len();
            let step = (8*diff+1).isqrt().div_ceil(2);
            // let offset = diff - triangular_number(step);
            let offset = diff - step * (step-1) / 2;
            self.calculate_seed_letter(2*step - 2 - offset, cache)
        };
        cache.insert(pos, res);
        res
    }

    pub fn generate(&self) -> String {
        let mut password = String::new();
        let mut cache = Cache::new();

        for pos in self.start-1..self.start-1+self.len {
            password.push(self.calculate_seed_letter(pos, &mut cache));
        }

        password
    }
}

const DAY: usize = 8;

fn parse(contents: String) -> Input {
    let mut lines = contents.lines();
    let seed = lines.next().unwrap().split(':').nth(1).unwrap().trim().to_owned();
    let start = lines.next().unwrap().split(':').nth(1).unwrap().trim().parse().unwrap();
    let len: usize = lines.next().unwrap().split(':').nth(1).unwrap().trim().parse().unwrap();

    Input { seed, start, len }
}

fn part1(input: Input) -> String {
    input.generate()
}

fn part2(mut input: Input) -> String {
    input.start += 100000000000000;
    input.generate()
}

pub fn answer() -> Result<(), io::Error>{
    let contents = read_to_string(format!("inputs/day{:02}", DAY))?;
    
    let input = parse(contents);
    
    println!("Part1:");
    let now = Instant::now();
    let part1_res = part1(input.clone());
    let elapsed = now.elapsed();
    println!("result = {part1_res}");
    println!("Time taken: {:.2?}", elapsed);

    println!("Part2:");
    let now = Instant::now();
    let part2_res = part2(input);
    let elapsed = now.elapsed();
    println!("result = {part2_res}");
    println!("Time taken: {:.2?}", elapsed);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let contents = "\
Seed: abcde
Password start: 60
Password length: 8";

        let input = parse(contents.to_string());

        let res = part1(input);

        assert_eq!(res.as_str(), "dceacbed");
    }

    #[test]
    fn test_part2() {
        let contents = "\
Seed: abcde
Password start: 60
Password length: 8";

        let input = parse(contents.to_string());

        let res = part2(input);

        assert_eq!(res.as_str(), "edebcaac");
    }
}
