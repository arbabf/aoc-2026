use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use std::collections::HashMap;

fn main() 
{
    let mut counts: HashMap<i32, i32> = HashMap::new();

    if let Ok(lines) = read_lines("./input.txt")
    {
        // Consumes the iterator, returns an (Optional) String
        for line in lines.map_while(Result::ok) 
        {
            let c = counts.entry(line.parse().expect("expected int")).or_insert(0);
            *c += 1;
        }
    }

    let mut counts: Vec<(&i32, &i32)> = counts.iter().collect();
    counts.sort_by(|a, b| a.1.cmp(b.1).reverse());

    let res = &counts[0..3].iter().fold(1, |a, b| a * b.0);
    println!("{res}");

    counts.reverse();

    let res_rev = &counts[0..3].iter().fold(1, |a, b| a * b.0);
    println!("{res_rev}");
}

// The output is wrapped in a Result to allow matching on errors.
// Returns an Iterator to the Reader of the lines of the file.
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, 
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}