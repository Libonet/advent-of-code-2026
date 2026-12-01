use std::{error::Error, fs::{self, read_to_string}, io::{self, Write}, path::Path, process::exit, time::Instant};
use advent_of_code_2026::answers;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();

    let num: i32 = if args.len() == 3 {
        if args[1] == "-d" || args[1] == "--day" {
            args[2].parse::<i32>()?
        } else if args[1] == "-m" || args[1] == "--make" {
            return add_new_day(args[2].parse()?);
        } else {
            exit(1);
        }
    } else {
        println!("Input the day to get the day's answer. (0 for all)");

        let stdin = io::stdin();

        let mut input = String::new();

        stdin.read_line(&mut input).expect("Should get a correct string");

        if input.starts_with("make") {
            let input = input.strip_prefix("make").unwrap();
            let day: i32 = input.trim().parse().expect("Should be a number after make");
            return add_new_day(day);
        }

        match input.trim_end().parse() {
            Ok(n) => n,
            Err(e) => {
                eprintln!("Error: {e}");
                exit(1);
            }
        }
    };


    if num != 0 {
        let now = Instant::now();
        get_day(num);
        let elapsed = now.elapsed();
        println!("Time taken for day {num}: {elapsed:?}");
    } else {
        let now = Instant::now();
        for day in 1..=12 {
            println!("\nDay {}\n", day);
            get_day(day);
        }
        let elapsed = now.elapsed();
        println!("Time taken for all days: {elapsed:?}");
    }

    Ok(())
}

fn get_day(num: i32) {
    match num {
        1 => get_answer(1, answers::day01::answer),
        // 2 => get_answer(2, answers::day02::answer),
        // 3 => get_answer(3, answers::day03::answer),
        // 4 => get_answer(4, answers::day04::answer),
        // 5 => get_answer(5, answers::day05::answer),
        // 6 => get_answer(6, answers::day06::answer),
        // 7 => get_answer(7, answers::day07::answer),
        // 8 => get_answer(8, answers::day08::answer),
        // 9 => get_answer(9, answers::day09::answer),
        // 10 => get_answer(10, answers::day10::answer),
        // 11 => get_answer(11, answers::day11::answer),
        // 12 => get_answer(12, answers::day12::answer),
        _ => {
            eprintln!("Error: Day should exist");
            exit(2);
        }
    }
}

fn get_answer(day: i32, answer: impl Fn() -> Result<(), io::Error>) {
    if let Err(e) = answer() {
        eprintln!("Error on Day {day}: {e}");
        exit(3);
    }
}

fn add_new_day(day: i32) -> Result<(), Box<dyn Error>> {
    let source = "./src/answers/base.rs";
    let dest_day = format!("day{:02}",day);
    let destination = "./src/answers/".to_string() + &dest_day + ".rs";

    if Path::new(&destination).exists() { 
        panic!("Trying to overwrite existing day!!!");
    }

    println!("Copying from {source} to {destination}");

    let mut base = read_to_string("./src/answers/base.rs").unwrap();
    let day_line = "const DAY: usize = ";
    let idx = base.find(day_line).unwrap();
    base.insert_str(idx + day_line.len(), day.to_string().as_str());
    let mut day_file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(destination)?;
    day_file.write_all(base.as_bytes())?;

    println!("Copy successful");

    let mut ans = fs::OpenOptions::new()
        .append(true)
        .open("./src/answers.rs")?;

    println!("Answers open to add mod");

    ans.write_all(&("pub mod ".to_string() + &dest_day + ";\n").into_bytes())?;

    Ok(())
}

