#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Reigion {
    numbers: [[i32; 3]; 3],
}
#[derive(Debug, Clone, Default, Copy, PartialEq, Eq)]
struct Board {
    boxes: [[Reigion; 3]; 3],
}
impl Board {
    pub fn new(numbers: [[i32; 9]; 9]) -> Result<Self, &'static str> {
        let mut b = Board::default();
        for row in 0..9 {
            for col in 0..9 {
                let val = numbers[row][col];
                match val {
                    0..10 => {
                        let b_row = row / 3;
                        let b_col = col / 3;
                        let n_row = row % 3;
                        let n_col = col % 3;
                        b.boxes[b_row][b_col].numbers[n_row][n_col] = val;
                    }
                    _ => return Err("invalid input"),
                }
            }
        }
        return Ok(b);
    }
}
//impl fmt::Display for Board {
//    fn fmt(&self, f: &mu8t fmt::Formatter<'_>) -> fmt::Result {
//        write!(f, "test");
//    }
//}

fn main() {
    let b = Board::new([
        [1, 2, 3, 4, 5, 6, 7, 8, 9],
        [1, 2, 3, 4, 5, 6, 7, 8, 9],
        [1, 2, 3, 4, 5, 6, 7, 8, 9],
        [1, 2, 3, 4, 5, 6, 7, 8, 9],
        [1, 2, 3, 4, 5, 6, 7, 8, 9],
        [1, 2, 3, 4, 5, 6, 7, 8, 9],
        [1, 2, 3, 4, 5, 6, 7, 8, 9],
        [1, 2, 3, 4, 5, 6, 7, 8, 9],
        [1, 2, 3, 4, 5, 6, 7, 8, 9],
    ]);
    println!("board: ");
}
