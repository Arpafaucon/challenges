type GData = u32;

pub struct GridSize {
    pub rows: usize,
    pub cols: usize,
}

impl GridSize {
    // fn neighbours(&self, row: usize, col: usize) {
    //     assert!(row < self.rows);
    //     assert!(col < self.cols);
    //     todo!("");
    // }
}

/// Coordinate convention
/// 0 --> y
/// |
/// |
/// v
///
/// x
pub struct Grid {
    pub size: GridSize,
    data: Vec<GData>, // size rows*cols, row-major storage
}

impl Grid {
    pub fn new(rows: usize, cols: usize) -> Self {
        Self {
            size: GridSize { rows, cols },
            data: vec![GData::default(); rows * cols],
        }
    }

    fn index(&self, x: usize, y: usize) -> Option<usize> {
        if x < self.size.rows && y < self.size.cols {
            Some(x * self.size.cols + y)
        } else {
            None
        }
    }

    pub fn get(&self, row: usize, col: usize) -> Option<&GData> {
        self.index(row, col).map(|ix| &self.data[ix])
    }

    pub fn set(&mut self, row: usize, col: usize, data: GData) -> Option<()> {
        self.index(row, col)
            .map(|ix| {
                self.data[ix] = data;
            })
    }
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn smoke() {
        let mut grid = Grid::new(3, 4);
        assert_eq!(grid.size.rows, 3);
        assert_eq!(grid.size.cols, 4);

        assert_eq!(grid.get(0, 0), Some(&0));

        assert!(grid.set(1, 1, 34).is_some());
        assert_eq!(grid.get(1, 1), Some(&34));
    }
}
