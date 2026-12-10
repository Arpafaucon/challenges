/// Approach is based on a dense grid
/// Could be improved by moving to a sparse data structure, in which we can query all non-empty cells in a bounding grid

use std::iter;

use aoc2026::grid::{Grid, GridSize};
use clap::Parser;

#[derive(Debug, Parser)]
#[command()]
struct Args {
    #[arg(long)]
    path: String,
    #[arg(long, default_value_t = false)]
    pm: bool,
}

#[derive(Debug)]
enum Error {
    InvalidSize,
    MismatchedSize,
    InvalidIndex,
    #[allow(unused)]
    UnsupportedChar(char),
}

fn main() {
    let args = Args::parse();
    let content = std::fs::read_to_string(args.path).unwrap();
    let grid = build_grid(&content).unwrap();

    let squares = if !args.pm {
        count_squares_rect(&grid)
    } else {
        count_squares_any_rotation(&grid)
    };
    println!("{squares}");
}

const GRID_EMPTY: u32 = 0u32;
const GRID_TREE: u32 = 1u32;

fn build_grid(def: &str) -> Result<Grid, Error> {
    let lines: Vec<&str> = def.lines().collect();
    let rows = lines.len();
    if rows == 0 {
        return Err(Error::InvalidSize);
    }
    let cols = lines[0].len();
    if cols == 0 {
        return Err(Error::InvalidSize);
    }
    let mut grid = Grid::new(rows, cols);
    for (row, line) in lines.iter().enumerate() {
        if line.len() != cols {
            return Err(Error::MismatchedSize);
        }
        for (col, char) in line.chars().enumerate() {
            let gridval = match char {
                '#' => GRID_TREE,
                '.' => GRID_EMPTY,
                u => return Err(Error::UnsupportedChar(u)),
            };
            grid.set(row, col, gridval).ok_or(Error::InvalidIndex)?;
        }
    }
    Ok(grid)
}

/// basic square search strategy
/// ............
/// ..A....b->..
/// ............
/// ............
/// ............
///
/// A goes down row by row,
/// B iterates on all trees on the same line and right of A
/// then we compute C and D and check
fn count_squares_rect(g: &Grid) -> usize {
    let mut square_count = 0usize;
    for row in 0..(g.size.rows) {
        let cols_of_trees_on_row: Vec<usize> = (0..(g.size.cols))
            .filter(|col| g.get(row, *col) == Some(&GRID_TREE))
            .collect();
        for (c1_index, c1) in cols_of_trees_on_row.iter().enumerate() {
            for &c2 in cols_of_trees_on_row.iter().skip(c1_index + 1) {
                let square_size = c2 - c1;
                let bottom_square_row = row + square_size;
                if bottom_square_row >= g.size.rows {
                    // no point continuing finding matches involving c1: this c2 + all future ones will
                    // will not create squares fitting on the grid
                    break;
                }
                if g.get(bottom_square_row, *c1) == Some(&GRID_TREE)
                    && g.get(bottom_square_row, c2) == Some(&GRID_TREE)
                {
                    // bingo !
                    println!("Found square ! tl=({row},{c1}), br=({bottom_square_row},{c2})");
                    square_count += 1;
                }
            }
        }
    }
    square_count
}

/// Extended version of count_squares_rect
/// strategy:
/// - A goes down line by line
/// - B is limited to the bottom left area of A (vertical included)
///
/// then we compute
/// - vector u=B-A
/// - its 90deg rotation v (counter-clockwise)
/// - C = A+v
/// - D = B+v
///
/// ..........
/// ..........
/// ...A......
/// ---o......
/// ...|......
/// ..B|......
/// ...|......
///
/// We can reduce the search area for B by observing that
/// x_c = x_a + y_b
fn count_squares_any_rotation(g: &Grid) -> usize {
    let mut square_count = 0usize;
    let mut num_checks = 0usize;

    for x_a in 0..(g.size.rows) {
        for y_a in 0..(g.size.cols) {
            if g.get(x_a, y_a).expect("invalid coord") == &GRID_EMPTY {
                continue;
            }
            // found a tree at A

            for (x_b, y_b) in clever_b_range(&g.size, (x_a, y_a)) {
                // for y_b in 0..=y_a {
                //     for x_b in (x_a + 1)..(g.size.rows) {
                if g.get(x_b, y_b).expect("invalid coord") == &GRID_EMPTY {
                    continue;
                }
                // found a tree at B
                let ((x_c, y_c), (x_d, y_d)) = compute_other_square_corners((x_a, y_a), (x_b, y_b));
                num_checks += 1;
                if g.get(x_c, y_c) == Some(&GRID_TREE) && g.get(x_d, y_d) == Some(&GRID_TREE) {
                    println!("Found square ! a=({x_a},{y_a}), b=({y_b},{y_b})");
                    square_count += 1;
                }
                // }
            }
        }
    }
    println!("Lookups: {num_checks}");
    square_count
}


fn compute_other_square_corners(
    (x_a, y_a): (usize, usize),
    (x_b, y_b): (usize, usize),
) -> ((usize, usize), (usize, usize)) {
    assert!(x_a < x_b);
    assert!(y_b <= y_a);
    let (v_x, v_y) = (y_a - y_b, x_b - x_a);

    ((x_a + v_x, y_a + v_y), (x_b + v_x, y_b + v_y))
}

/// better compute b to avoid out of bounds checks
/// we want to avoid iterating on points that would cause C or D to be out of the grid
/// by construction, C is always right and above D, so we need only to check
/// y_c < Y <=> x_b < Y + x_a - y_a   [horizontal '!!' line below]
/// x_d < X <=> y_b > x_b + y_a - X   [diagonal '!!' line below]
/// That gives us a shape like this
/// .........
/// .....A...
/// !ooooo...
/// !!oooo...
/// !!!ooo...
/// !!!!!!...
/// !!!!!!...
/// where
/// o -> to sample
/// ! -> no need to sample, at least one other corner will be out of bounds
fn clever_b_range(
    grid_size: &GridSize,
    (x_a, y_a): (usize, usize),
) -> impl Iterator<Item = (usize, usize)> {
    let x_b_max = grid_size.rows.min(grid_size.cols - y_a + x_a);
    ((x_a + 1)..x_b_max).flat_map(move |x| {
        let y_min = (x + y_a + 1).saturating_sub(grid_size.rows); // y > y_a + x - X -> y >= max(0, ... +1)
        iter::zip(iter::repeat(x), y_min..=y_a)
    })
}
#[cfg(test)]
mod test {
    use aoc2026::grid::GridSize;

    use crate::{build_grid, clever_b_range, compute_other_square_corners, count_squares_any_rotation, count_squares_rect};

    const PATTERN_1: &str = "#...#\n.....\n.....\n.....\n#...#";

    const PATTERN_4: &str = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";

    const PATTERN_5: &str = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
    const PATTERN_6: &str = ".#...\n....#\n.....\n#....\n...#.";

    #[test]
    fn p1() {
        let grid = build_grid(PATTERN_1).unwrap();
        assert_eq!(grid.get(0, 0), Some(&1));
        assert_eq!(count_squares_rect(&grid), 1);
    }
    #[test]
    fn p4() {
        let grid = build_grid(PATTERN_4).unwrap();
        assert_eq!(count_squares_rect(&grid), 1);
    }
    #[test]
    fn p5() {
        let grid = build_grid(PATTERN_5).unwrap();
        assert_eq!(count_squares_rect(&grid), 5);
    }
    #[test]
    fn p6() {
        let grid = build_grid(PATTERN_6).unwrap();
        assert_eq!(count_squares_any_rotation(&grid), 1);
    }

    #[test]
    fn test_clever_range() {
        let d_a = (2, 5);
        let u1: Vec<(usize, usize)> = clever_b_range(&GridSize { rows: 8, cols: 9 }, d_a).collect();
        for d_b in &u1 {
            let (d_c, d_d) = compute_other_square_corners(d_a, *d_b);
            println!("{d_a:?}, {d_b:?}, {d_c:?}, {d_d:?}");
        }

        assert_eq!(
            u1,
            vec![
                (3, 1),
                (3, 2),
                (3, 3),
                (3, 4),
                (3, 5),
                (4, 2),
                (4, 3),
                (4, 4),
                (4, 5),
                (5, 3),
                (5, 4),
                (5, 5)
            ]
        )
    }
}
