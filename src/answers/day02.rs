use std::collections::HashMap;
use std::{fs::read_to_string, io};
use std::time::Instant;

type Input = String;

const DAY: usize = 2;

fn parse(contents: String) -> Input {
    contents
}

fn jump_to(curr: char, to: char, cache: &mut HashMap<(char, char), i32>) -> i32 {
    if let Some(res) = cache.get(&(curr,to)) {
        return *res;
    }

    let pattern = "roygbv";
    let curr_id = pattern.find(curr).unwrap();
    let pat_cycle = pattern.chars().cycle();
    for (to_id,c) in pat_cycle.skip(curr_id+1).enumerate() {
        if c == to {
            cache.insert((curr,to), to_id as i32 + 1);
            return to_id as i32 + 1;
        }
    }

    unreachable!()
}

fn part1(input: &Input) -> i32 {
    let mut curr = 'r';
    let mut res = 0;
    let mut c_map = HashMap::new();
    for c in input.chars() {
        if !"roygbv".contains(c) { continue; }
        res += jump_to(curr, c, &mut c_map);
        curr = c;
    }
    res
}

fn part2(input: &Input) -> i32 {
    let mut curr = 'r';
    let mut res = 0;
    let mut c_map = HashMap::new();
    let mut c_apps = HashMap::new();
    let pattern = "roygbv";
    for c in pattern.chars() {
        for to in pattern.chars() {
            let _ = jump_to(c, to, &mut c_map);
        }
    }

    for c in input.chars() {
        c_apps.entry(c)
            .and_modify(|val| *val += 1)
            .or_insert(1);
    }

    let best_next_char = |curr, c_apps: &HashMap<char, i32>| {
        let mut dists = Vec::with_capacity(pattern.len());
        for to in pattern.chars() {
            dists.push((to, c_map[&(curr, to)]));
        }
        dists.sort_by_key(|(_,val)| *val);
        for (k, val) in dists.into_iter().rev() {
            if let Some(&apps) = c_apps.get(&k)
                && apps > 0 {
                return Some((k, val));
            }
        }
        
        None
    };
    while let Some(&apps) = c_apps.get(&curr)
        && apps > 0 {
            res += apps * 6;
            c_apps.entry(curr)
                .and_modify(|val| *val = 0);
            let bnc = best_next_char(curr, &c_apps);
            if let Some((next, jump)) = bnc {
                res += jump;
                c_apps.entry(next)
                    .and_modify(|val| *val -= 1);
                curr = next;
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
        let contents = "vbgyor";

        let input = parse(contents.to_string());

        let res = part1(&input);

        assert_eq!(res, 30);
    }

    #[test]
    fn test_part2() {
        let contents = "roygbvroygbvroygbv";

        let input = parse(contents.to_string());

        let res = part2(&input);

        assert_eq!(res, 103);
    }
}
