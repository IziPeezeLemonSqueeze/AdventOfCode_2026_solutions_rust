use std::fmt::Error;
use std::fs;
use std::io;
pub struct Square {
    x1: usize,
    y1: usize,

    x2: usize,
    y2: usize,

    x3: usize,
    y3: usize,

    x4: usize,
    y4: usize,
}

impl Square {
    fn new(
        x1: usize,
        y1: usize,
        x2: usize,
        y2: usize,
        x3: usize,
        y3: usize,
        x4: usize,
        y4: usize,
        mtx: &Vec<Vec<char>>,
    ) -> Option<Square> {
        if x1 > mtx.len()
            || y1 > mtx.len()
            || x2 > mtx.len()
            || y2 > mtx.len()
            || x3 > mtx.len()
            || y3 > mtx.len()
            || x4 > mtx.len()
            || y4 > mtx.len()
        {
            return None;
        }
        let corner_0 = mtx.get(x1)?.get(y1)?;

        let corner_1 = mtx.get(x2)?.get(y2)?;

        let corner_2 = mtx.get(x3)?.get(y3)?;

        let corner_3 = mtx.get(x4)?.get(y4)?;

        if corner_0 == &'#' && corner_1 == &'#' && corner_2 == &'#' && corner_3 == &'#' {
            //println!("{x1}:{y1} {x2}:{y2}\n{x3}:{y3} {x4}:{y4} \n");
            return Some(Self {
                x1,
                y1,
                x2,
                y2,
                x3,
                y3,
                x4,
                y4,
            });
        }

        None
    }
}

fn main() -> io::Result<()> {
    let input: String =
        fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/res/input.txt"))?;

    let mut matrix: Vec<Vec<char>> = vec![];

    for ele in input.split("\r\n") {
        matrix.push(ele.chars().collect::<Vec<char>>());
    }
    //println!("{:?}", matrix.get(0).unwrap_or(&Vec::new()));

    let mut sqrs: Vec<Square> = vec![];

    for x in 0..matrix.len() {
        for y in 0..matrix.len() {
            for size_mult in 1..matrix.len() {
                if x + size_mult > matrix.len() {
                    continue;
                }
                if y + size_mult > matrix.len() {
                    continue;
                }
                //println!("X: {} Y: {}", x, y);
                let sq = Square::new(
                    x,
                    y,
                    x + size_mult,
                    y,
                    x,
                    y + size_mult,
                    x + size_mult,
                    y + size_mult,
                    &matrix,
                );

                /* UNCOMMENT FOR PART ONE
                if let Some(square) = sq {
                    sqrs.push(square);
                }
                */

                /* UNCOMMENT FOR PART TWO
                for g in 0..size_mult {
                    let sq_rotate = rotate(x, y, &matrix, size_mult, g);
                    if let Some(square) = sq_rotate {
                        sqrs.push(square);
                    }
                }
                */
            }
        }
    }

    println!("SOLUTION {}", sqrs.len());
    Ok(())
}

fn rotate(
    x: usize,
    y: usize,
    matrix: &Vec<Vec<char>>,
    size: usize,
    grade: usize,
) -> Option<Square> {
    Square::new(
        x,
        y + grade,
        x + grade,
        y + size,
        x + size,
        y + size - grade,
        x + size - grade,
        y,
        matrix,
    )
}
