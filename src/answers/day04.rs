use std::{fs::read_to_string, io};
use std::time::Instant;

type Input = Vec<Vec<i32>>;

const DAY: usize = 4;

fn parse(contents: String) -> Input {
    contents.lines()
        .map(|line| line.trim().chars().map(|c| 
                match c {
                    '?' => 0,
                    'r' => 1,
                    'o' => 2,
                    'y' => 3,
                    'g' => 4,
                    'b' => 5,
                    'v' => 6,
                    _ => -1,
                }
                ).collect()
            )
        .collect()
}

fn barcode(code: &[i32]) -> String {
    let mut res = String::with_capacity(code.len());
    for v in code {
        let parsed = match v {
            0 => '?',
            1 => 'r',
            2 => 'o',
            3 => 'y',
            4 => 'g',
            5 => 'b',
            6 => 'v',
            _ => 'e',
        };
        res.push(parsed);
    }
    res
}

fn part1(input: &Input) -> i32 {
    let mut costs = 0;
    'line: for line in input {
        // println!("ruined barcode: {}", barcode(line));
        let mut size = 1;
        'sizes: while size < line.len() {
            let mut pat = vec![0; size];
            for chunk in line.chunks(size) {
                for (p_color, color) in pat.iter_mut().zip(chunk.iter()) {
                    match (*p_color, color) {
                        (0,_) => *p_color = *color,
                        (_,0) => {},
                        (_,_) => {
                            if p_color != color {
                                size += 1;
                                continue 'sizes;
                            }
                        }
                    }
                }
            }
            costs += pat.len() as i32;
            // println!("fixed: {}", barcode(&pat.into_iter()
                    // .map(|v| if v==0 { 2 } else { v })
                    // .collect::<Vec<i32>>()
                    // ));
            continue 'line;
        }
        costs += line.len() as i32;
    }
    costs
}

fn part2(input: &Input) -> i32 {
    part1(&vec![input.concat()])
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
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

        let input = parse(contents.to_string());

        let res = part1(&input);

        assert_eq!(res, 16);
    }
}
