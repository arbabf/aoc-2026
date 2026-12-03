use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use std::cmp::max;

fn main() {
    let mut count = 0;
    let mut grid: Vec<Vec<u8>> = vec![]; // evil nested vec

    if let Ok(lines) = read_lines("./test8.txt") {
        // Consumes the iterator, returns an (Optional) String
        for line in lines.map_while(Result::ok) {
            grid.push(line.into_bytes());
        }
    }

    #[cfg(false)]
    for i in 0..grid.len() {
        for j in 0..grid.len() {
            let max_val = max(i, j);
            for k in max_val+1..grid.len() {
                let offset = k - max_val;
                // oh no this is bad
                if grid[i][j] == b'#' && grid[i + offset][j] == b'#' && grid[i][j+offset] == b'#' && grid[i + offset][j+offset] == b'#' {
                    count += 1;
                }
            }
        }
    }

    #[cfg(true)]
    let mut points: Vec<(usize, usize)> = vec![];
    for i in grid.iter().enumerate() {
        for val in i.1.iter().enumerate() {
            if *val.1 == b'#' {
                points.push((i.0, val.0));
            }
        }
    }

    //println!("{:?}", points);

    for i in 0..points.len() {
        for j in i+1..points.len() {
            
            let tp: (i32, i32) = transpose(points[i], points[j]);

            if tp.0 < 0 || tp.1 < 0 || tp.0 >= grid.len() as i32 || tp.1 >= grid.len() as i32 {
                continue
            }

            let tp: (usize, usize) = (tp.0 as usize, tp.1 as usize);

            let p4: (usize, usize) = (tp.0 + points[j].0 - points[i].0, tp.1 + points[j].1 - points[i].1);
            // will never be negative since we already tested for any tp being negative,
            // and the transpose negates any negativity we would otherwise have from subtraction
            if p4.0 >= grid.len() || p4.1 >= grid.len() {
                continue
            }
            
            //println!("p1: {:?}, p2: {:?}, p3: {:?}, p4: {:?}", points[i], points[j], tp, p4);
            if grid[tp.0][tp.1] == b'#' && grid[p4.0][p4.1] == b'#' {
                count += 1;
            }
        }
    }

    // this code double-counts squares so we divide our total by 2 to get the correct total
    count /= 2;

    println!("{count}");
}

// given p1 and p2, returns a new point whose line segment to p1 is perpendicular to the line segment of p1->p2 (i.e. p1->p2 rotated 90 degrees)
fn transpose(p1: (usize, usize), p2: (usize, usize)) -> (i32, i32) {
    // oh NO this is WORSE!!!
    let diff: (i32, i32) = (p1.0 as i32 - p2.0 as i32, p1.1 as i32 - p2.1 as i32);

    if diff.1 >= 0 {
        (p1.0 as i32 + diff.1, p1.1 as i32 - diff.0)
    }
    else {
        (p1.0 as i32 - diff.1, p1.1 as i32 + diff.0)
    }
}

// The output is wrapped in a Result to allow matching on errors.
// Returns an Iterator to the Reader of the lines of the file.
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}