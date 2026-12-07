use std::collections::HashMap;
use std::collections::{HashSet, VecDeque};

fn main() {
    #[derive(Debug)]
    enum Operation {
        StartNumberSeven,
        MultFive,
        OneToNine,
        SubThree,
        OCT,
        ZeroToFive,
        Nine,
        MultNine,
        BKSP,
    }

    impl Operation {
        const ALL: [Operation; 9] = [
            Operation::StartNumberSeven,
            Operation::MultFive,
            Operation::OneToNine,
            Operation::SubThree,
            Operation::OCT,
            Operation::ZeroToFive,
            Operation::Nine,
            Operation::MultNine,
            Operation::BKSP,
        ];
    }

    let max_passi: Option<u32> = None; // PART UNO METTERE Some(3)
    let limite_4_cifre = true;

    let mut trovati: HashSet<String> = HashSet::new();
    let mut coda: VecDeque<(String, u32)> = VecDeque::new();

    coda.push_back(("0".into(), 0));

    while let Some((n, passi)) = coda.pop_front() {
        if Some(passi) == max_passi {
            continue;
        }
        for op in &Operation::ALL {
            let mut result: String = n.clone();
            match op {
                Operation::StartNumberSeven => {
                    if result == "0" {
                        result = "7".into()
                    } else {
                        if result.len() < 4 {
                            result.push('7');
                        }
                    }
                }
                Operation::MultFive => {
                    let res = result.parse::<i32>().unwrap() * 5;
                    if res <= 9999 {
                        result = res.to_string();
                    }
                }
                Operation::OneToNine => result = result.replace('1', "9"),
                Operation::SubThree => result = (result.parse::<i32>().unwrap() / 3).to_string(),
                Operation::OCT => result = format!("{:o}", result.parse::<i32>().unwrap()),
                Operation::ZeroToFive => result = result.replace('0', "5"),
                Operation::Nine => {
                    if result == "0" {
                        result = "9".into()
                    } else {
                        if result.len() < 4 {
                            result.push('9');
                        }
                    }
                }
                Operation::MultNine => {
                    let res = result.parse::<i32>().unwrap() * 9;
                    if res <= 9999 {
                        result = res.to_string();
                    }
                }
                Operation::BKSP if result == "0" => {
                    result = "0".into();
                }
                Operation::BKSP if result.len() == 1 => {
                    result = "0".into();
                }
                Operation::BKSP => {
                    result.remove(result.len() - 1);
                }
            };
            if limite_4_cifre && result.len() > 4 {
                continue;
            }
            if trovati.insert(result.clone()) {
                coda.push_back((result, passi + 1));
            }
        }
    }
    let mut total_res = 0;
    for res in trovati {
        // println!("{} -> {:?}", res, comb);
        total_res += res.parse::<i64>().unwrap();
    }
    println!("SOLUTION - {}", total_res);
}
