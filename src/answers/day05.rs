use std::collections::HashSet;
use std::{fs::read_to_string, io};
use std::time::Instant;

enum Ops {
    Val(i32),
    Mul(i32),
    Div(i32),
    Rep(i32, i32),
    Oct,
    Bksp,
}

impl Ops {
    fn exec(&self, state: i32) -> i32 {
        match self {
            Ops::Val(v) => (state*10) + v,
            Ops::Mul(v) => state * v,
            Ops::Div(v) => state / v,
            Ops::Rep(a, b) => {
                let mut st_v = Vec::new();
                let mut aux = state;
                let replace = |dig| {
                    if dig == *a {
                        *b
                    } else {
                        dig
                    }
                };
                if aux == 0 {
                    st_v.push(replace(0));
                } else {
                    while aux > 0 {
                        let dig = aux % 10;
                        st_v.push(replace(dig));
                        aux /= 10;
                    }
                }
                for v in st_v.iter().rev() {
                    aux *= 10;
                    aux += v;
                }
                aux
            },
            Ops::Oct => { format!("{state:o}").parse().unwrap() },
            Ops::Bksp => { state / 10 },
        }
    }
}

type Input = Vec<Ops>;

const DAY: usize = 5;

fn parse(contents: String) -> Input {
    contents.split_whitespace()
        .map(|token| &token[1..token.len()-1])
        .map(|token| match token {
            "oct" => Ops::Oct,
            "bksp" => Ops::Bksp,
            _ => {
                match &token[0..1] {
                    "*" => Ops::Mul(token[1..].trim().parse().unwrap()),
                    "/" => Ops::Div(token[1..].trim().parse().unwrap()),
                    _ => {
                        let mut split = token.split("->");
                        let a = split.next().unwrap().trim().parse().unwrap();
                        if let Some(b) = split.next() {
                            Ops::Rep(a, b.trim().parse().unwrap())
                        } else {
                            Ops::Val(a)
                        }
                    }
                }
            }
        })
        .collect()
}

fn part1(input: &Input) -> i32 {
    let mut vals = HashSet::new();
    for i in 0..input.len() {
        for j in 0..input.len() {
            for k in 0..input.len() {
                vals.insert(input[k].exec(input[j].exec(input[i].exec(0))));
            }
        }
    }
    vals.iter().sum()
}

fn part2(input: &Input) -> i32 {
    let mut known = HashSet::new();
    let mut candidates = Vec::new();
    let mut test = |op: &Ops,state,candidates: &mut Vec<i32>| {
        let res = op.exec(state);
        if res <= 9999 && known.insert(res) {
            candidates.push(res);
        }
    };
    for op in input {
        test(op,0,&mut candidates);
    }

    while let Some(st) = candidates.pop() {
        for op in input {
            test(op,st,&mut candidates);
        }
    }

    known.iter().sum()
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
        let contents = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        let input = parse(contents.to_string());

        let res = part1(&input);

        assert_eq!(res, 4268);
    }

    #[test]
    fn test_part2() {
        let contents = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        let input = parse(contents.to_string());

        let res = part2(&input);

        assert_eq!(res, 35332647);
    }
}
