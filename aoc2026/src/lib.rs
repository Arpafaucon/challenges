use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

pub mod grid;
pub mod cli;

// The output is wrapped in a Result to allow matching on errors
// Returns an Iterator to the Reader of the lines of the file.
pub fn read_lines<P>(filename: P) -> io::Lines<io::BufReader<File>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename).unwrap();
    io::BufReader::new(file).lines()
}

#[cfg(test)]
mod tests {
    use std::io::Write;

use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_read_file() {
        // setup
        let mut fpath = NamedTempFile::new().unwrap();
        fpath.write_all(b"a\nb\nc\nd").unwrap();
        let content = read_lines(fpath.path()).filter_map(|c| { c.ok() });
        let line_vector: Vec<String> = content.collect();
        assert_eq!(line_vector, vec!["a", "b", "c", "d"]);
    }
}
