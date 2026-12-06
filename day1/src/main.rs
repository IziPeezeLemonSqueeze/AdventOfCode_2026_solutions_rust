use std::collections::HashMap;
use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/res/input.txt"));

    let Some(res_input) = input.ok() else {
        return Ok(());
    };

    let mut collector: HashMap<i32, i32> = HashMap::new();

    let numbers: Vec<i32> = res_input
        .split("\r\n")
        .map(|n| n.parse::<i32>().unwrap_or(0))
        .collect();

    numbers.iter().for_each(|f| {
        if !collector.contains_key(f) {
            collector.insert(*f, 1);

            return;
        }

        let Some(time_found) = collector.get(f) else {
            return;
        };

        collector.insert(*f, time_found + 1);
    });

    let mut co: Vec<(&i32, &i32)> = collector.iter().collect();

    co.sort_by(|a, b| b.1.cmp(a.1));
    let ck: Vec<&i32> = co.iter().take(3).map(|(k, _)| *k).collect();

    let ck_rev: Vec<&i32> = co.iter().rev().take(3).map(|(k, _)| *k).collect();

    println!("{}", ck[0] * ck[1] * ck[2]);
    println!("{}", ck_rev[0] * ck_rev[1] * ck_rev[2]);

    Ok(())
}
