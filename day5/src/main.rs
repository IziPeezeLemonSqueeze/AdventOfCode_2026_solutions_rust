use std::collections::HashMap;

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

    /*     let n = Operation::ALL.len();
       for mask in 1..(1u64 << n) {
           let comb: Vec<&Operation> = (0..n)
               .filter(|i| mask & (1 << i) != 0)
               .map(|i| &Operation::ALL[i])
               .collect();

           combination_button.push(comb);
       }
    */
    let mut combination_button: Vec<Vec<&Operation>> = Vec::new();
    let mut depth: Vec<Vec<&Operation>> = vec![vec![]];

    // FOR SOLUTION PART ONE = 3, PART TWO = 9
    let max_button_sequence = 3;

    for _ in 0..max_button_sequence {
        let mut next_seq = Vec::new();
        for seq in &depth {
            for op in Operation::ALL.iter() {
                let mut new_seq = seq.clone();
                new_seq.push(op);
                next_seq.push(new_seq);
            }
        }
        combination_button.extend_from_slice(&next_seq);
        depth = next_seq;
    }

    if combination_button.is_empty() {
        println!("NO COMB")
    }

    let mut operation_results: HashMap<String, Vec<&Operation>> = HashMap::new();
    println!("{}", combination_button.len());
    for comb in combination_button {
        println!("COMB: {:?}", comb);

        let mut result: String = "0".into();
        for op in &comb {
            match op {
                Operation::StartNumberSeven => {
                    if result == "0" {
                        result = "7".into()
                    } else {
                        result.push('7');
                    }
                }
                Operation::MultFive => result = (result.parse::<i32>().unwrap() * 5).to_string(),
                Operation::OneToNine => result = result.replace('1', "9"),
                Operation::SubThree => result = (result.parse::<i32>().unwrap() / 3).to_string(),
                Operation::OCT => result = format!("{:o}", result.parse::<i32>().unwrap()),
                Operation::ZeroToFive => result = result.replace('0', "5"),
                Operation::Nine => {
                    if result == "0" {
                        result = "9".into()
                    } else {
                        result.push('9');
                    }
                }
                Operation::MultNine => result = (result.parse::<i32>().unwrap() * 9).to_string(),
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
        }
        operation_results.insert(result, comb.clone());
    }

    //println!("\n");
    let mut total_res = 0;
    for (res, comb) in operation_results {
        // println!("{} -> {:?}", res, comb);

        total_res += res.parse::<i32>().unwrap();
    }

    println!("SOLUTION - {}", total_res);
}
