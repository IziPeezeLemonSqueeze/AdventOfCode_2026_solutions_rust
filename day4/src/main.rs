use std::{fs, io};

fn main() -> io::Result<()> {
    let input: String =
        fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/res/input.txt"))?;

    //    let dictionary: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut total = 0;

    let lines = input.lines().map(str::to_owned).reduce(|mut all, l| {
        all.push_str(&l);
        all
    });
    for barcode in lines {
        let max_len = barcode.len();

        'chuckfor: for chunk in 1..=max_len {
            let mut pattern = barcode[0..chunk].chars().collect::<Vec<_>>();
            println!("{} {:?}", chunk, pattern);
            let mut indices = (0..pattern.len()).into_iter().cycle();
            for c in barcode.chars() {
                let current_index = indices.next().unwrap();
                if c == '?' {
                    continue;
                }

                let pattern_char = pattern[current_index];
                if pattern_char == '?' {
                    pattern[current_index] = c;
                    continue;
                }
                if pattern_char != c {
                    continue 'chuckfor;
                }
            }
            println!("{:?}", pattern);
            total += pattern.len();
            break;
        }

        /*         if barcode.contains("?") {
            let all_question_mark = barcode.replace("?", "");

            if all_question_mark.len() <= 1 {
                total += 1;
                continue;
            }
        } else if barcode.contains("?") {
            total += barcode.len();
        } */
    }

    println!("SOLUTION {}", total);
    Ok(())
}
