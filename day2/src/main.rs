use std::cmp::Ordering;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    let mut sum: i32 = 0;
    let mut cur: i32 = 1; // 'r'
    const NUM_CHARS: i32 = 6;

    if let Ok(lines) = read_lines("./input.txt") {
        // Consumes the iterator, returns an (Optional) String
        for line in lines.map_while(Result::ok) {
            for char in line.chars() {
                let new = match char {
                    'r' => 1,
                    'o' => 2,
                    'y' => 3,
                    'g' => 4,
                    'b' => 5,
                    'v' => 6,
                    _ => 0,
                };

                match cur.cmp(&new) {
                    Ordering::Less => sum += new - cur,
                    _ => sum += NUM_CHARS - (cur - new), // need to overflow if the new value is equal
                };
                cur = new;
            }

            println!("{sum}");

            sum = 0;
            cur = 6; // still 'r'

            let char_value = |a: &char| match a {
                'r' => 6,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => 0,
            };

            let mut line_vec: Vec<char> = line.chars().collect();
            line_vec.sort_by_key(|a| std::cmp::Reverse(char_value(a)));

            for char in line_vec.iter() {
                let new = char_value(char);

                match cur.cmp(&new) {
                    Ordering::Less => sum += new - cur,
                    _ => sum += NUM_CHARS - (cur - new),
                };

                cur = new;
            }

            println!("{sum}");
        }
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
