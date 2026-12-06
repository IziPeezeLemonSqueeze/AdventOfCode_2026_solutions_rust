use std::collections::HashMap;
use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let waypoints: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

    let input: Vec<char> = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/res/input.txt"))?.chars().collect();

    let mut tot_steps = 0;

    let mut step = 0;

    let target = input.len();
    println!("PROG LEN: {}", target);
    let mut idx = 0;

    while idx < target {
        for waypoint in waypoints.iter() {
            if input.get(idx) == Some(waypoint) {
                idx += 1;

                step = step + (tot_steps - step);
            }
            tot_steps += 1;
        }
    }

    println!("SOLUTION - PART ONE: {}", step);

    let mut letters_counter: HashMap<char, usize> = HashMap::new();

    for ele in input {
        if !letters_counter.contains_key(&ele) {
            letters_counter.insert(ele, 1);
        } else {
            let Some(v) = letters_counter.get(&ele) else {
                continue;
            };
            letters_counter.insert(ele, v + 1);
        }
    }

    println!("LC: {:?}", &letters_counter);

    let mut new_prog: String = String::new();
    new_prog.push_str(&"r".repeat(*letters_counter.get(&'r').unwrap_or(&0_usize)));
    new_prog.push_str(&"v".repeat(*letters_counter.get(&'v').unwrap_or(&0_usize)));
    new_prog.push_str(&"b".repeat(*letters_counter.get(&'b').unwrap_or(&0_usize)));
    new_prog.push_str(&"g".repeat(*letters_counter.get(&'g').unwrap_or(&0_usize)));
    new_prog.push_str(&"y".repeat(*letters_counter.get(&'y').unwrap_or(&0_usize)));
    new_prog.push_str(&"o".repeat(*letters_counter.get(&'o').unwrap_or(&0_usize)));

    idx = 0;
    tot_steps = 6;
    step = 0;
    let new_prog_char: Vec<char> = new_prog.chars().collect();
    println!(
        "NEW PROG: {:?} \nNEW PROG LEN: {}",
        new_prog,
        new_prog_char.len()
    );
    while idx < target {
        for waypoint in waypoints.iter() {
            if new_prog_char.get(idx) == Some(waypoint) {
                idx += 1;
                step = step + (tot_steps - step);
            }
            tot_steps += 1;
        }
    }

    println!("SOLUTION - PART TWO: {}", step);
    Ok(())
}
