use std::collections::HashSet;
use std::io;

fn sanitize_string(s: &str) -> String {
    let trimmed = s.trim().to_uppercase();
    trimmed.chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

fn trim_string(s: &str) -> String {
    s.chars().take(3).collect()
}

fn sanitize_month(s: &str) -> String {
    let month = trim_string(&sanitize_string(s));

    match month.as_str() {
        "JAN" | "FEB" | "MAR" | "APR" | "MAY" | "JUN" |
        "JUL" | "AUG" | "SEP" | "OCT" | "NOV" | "DEC" => month,
        _ => {
            println!("Invalid month, defaulting to JAN.");
            "JAN".to_string()
        }
    }
}

fn sanitize_day(s: &str) -> String {
    let day = trim_string(&sanitize_string(s));

    match day.as_str() {
        "SUN" | "MON" | "TUE" | "WED" | "THU" | "FRI" | "SAT" => day,
        _ => {
            println!("Invalid day, defaulting to SUN.");
            "SUN".to_string()
        }
    }
}

fn sanitize_date(s: &str) -> String {
    let date = sanitize_string(s);

    match date.parse::<u32>() {
        Ok(num) if num >= 1 && num <= 31 => num.to_string(),
        _ => {
            println!("Invalid date, defaulting to 1.");
            "1".to_string()
        }
    }
}

fn get_target() -> (String, String, String) {
    let mut in_month = String::new();
    let mut in_date = String::new();
    let mut in_day = String::new();

    println!("Enter month:");
    io::stdin().read_line(&mut in_month).expect("Failed");

    println!("Enter date:");
    io::stdin().read_line(&mut in_date).expect("Failed");

    println!("Enter day:");
    io::stdin().read_line(&mut in_day).expect("Failed");

    let month = sanitize_month(&mut in_month);
    let date = sanitize_date(&mut in_date);
    let day = sanitize_day(&mut in_day);

    (month, date, day)
}

// A struct to represent a single polyomino piece and its rotations
#[derive(Debug, Clone)]
pub struct Piece {
    // The base shape, represented by a vector of relative coordinates
    pub shape: Vec<(i32, i32)>,
    // A collection of all unique orientations of the shape
    pub orientations: Vec<Vec<(i32, i32)>>,
}

impl Piece {
    // A constructor function to create a new piece
    pub fn new(shape: Vec<(i32, i32)>) -> Self {
        let orientations = Self::generate_orientations(&shape);
        Self {
            shape,
            orientations,
        }
    }

    // Generates all unique rotations and flips
    fn generate_orientations(base_shape: &Vec<(i32, i32)>) -> Vec<Vec<(i32, i32)>> {
        let mut all_orientations = HashSet::new();

        // Add all rotations of the original shape
        let original_rotations = Self::generate_rotations(base_shape);
        for shape in original_rotations {
            all_orientations.insert(shape);
        }

        // Generate flipped shape
        let flipped_shape: Vec<(i32, i32)> = base_shape.iter().map(|(x, y)| (-x, *y)).collect();

        // Add all rotations of flipped shape
        let flipped_rotations = Self::generate_rotations(&flipped_shape);
        for shape in flipped_rotations {
            all_orientations.insert(shape);
        }

        all_orientations.into_iter().collect()
    }

    // A private helper function to generate all unique rotations
    fn generate_rotations(base_shape: &Vec<(i32, i32)>) -> Vec<Vec<(i32, i32)>> {
        let mut all_rotations = Vec::new();
        let mut current_rotation = base_shape.clone();

        for _ in 0..4 { // Rotate 4 times (0, 90, 180, 270 degrees)
            // Push a normalized version of the current rotation
            let normalized = Self::normalize_shape(&current_rotation);
            if !all_rotations.contains(&normalized) {
                all_rotations.push(normalized);
            }

            // Perform the next 90-degree rotation (x' = -y, y' = x)
            current_rotation = current_rotation.iter().map(|(x, y)| (-y, *x)).collect();
        }

        all_rotations
    }

    // A private helper to normalize the shape's coordinates
    // This shifts the shape so its top-leftmost block is at (0, 0)
    // All y coordinates must be non-negative, but x can be negative.
    // This is to account for "sliding" into place, since the DFS solver
    // will try available spaces from top to bottom first, then left to right.
    fn normalize_shape(shape: &Vec<(i32, i32)>) -> Vec<(i32, i32)> {
        if shape.is_empty() {
            return Vec::new();
        }

        // First shift up to y=0
        let min_y = shape.iter().min_by_key(|(_, y)| y).unwrap().1;

        let normalized_y: Vec<(i32, i32)> = shape.iter()
            .map(|(x, y)| (*x, y - min_y))
            .collect();

        // Next shift left to place on (0, 0)
        let shift_x = normalized_y.iter().filter(|&&(_, y)| y == 0)
            .map(|&(x, _)| x).min().unwrap();

        let mut normalized: Vec<(i32, i32)> = normalized_y.iter()
            .map(|(x, y)| (x - shift_x, *y))
            .collect();

        // Sort the coordinates for consistent comparison
        normalized.sort();
        normalized
    }
}

// A function to initialize the collection of all unique pieces
pub fn create_pieces() -> Vec<Piece> {
    let mut pieces = Vec::new();

    // XXXXX
    pieces.push(Piece::new(vec![(0, 0), (1, 0), (2, 0), (3, 0), (4, 0)]));

    // XXX
    // X
    // X
    pieces.push(Piece::new(vec![(0, 0), (1, 0), (2, 0), (0, 1), (0, 2)]));

    // XXXX
    // X
    pieces.push(Piece::new(vec![(0, 0), (1, 0), (2, 0), (3, 0), (0, 1)]));

    // XXX
    // XX
    pieces.push(Piece::new(vec![(0, 0), (1, 0), (2, 0), (0, 1), (1, 1)]));

    // X
    // XXX
    //  X
    pieces.push(Piece::new(vec![(0, 0), (0, 1), (1, 1), (2, 1), (1, 2)]));

    // XXXX
    //  X
    pieces.push(Piece::new(vec![(0, 0), (1, 0), (2, 0), (3, 0), (1, 1)]));

    // X
    // XXX
    // X
    pieces.push(Piece::new(vec![(0, 0), (0, 1), (1, 1), (2, 1), (0, 2)]));

    // XXX
    // X X
    pieces.push(Piece::new(vec![(0, 0), (1, 0), (2, 0), (0, 1), (2, 1)]));

    // XX
    //  XXX
    pieces.push(Piece::new(vec![(0, 0), (1, 0), (1, 1), (2, 1), (3, 1)]));

    // X
    // XXX
    //   X
    pieces.push(Piece::new(vec![(0, 0), (0, 1), (1, 1), (2, 1), (2, 2)]));

    pieces
}

#[derive(Debug, Clone)]
pub struct Board {
    // The grid field will be of a fixed size based on the constants
    grid: Vec<Vec<String>>,
    // Used pieces
    used_pieces: HashSet<usize>,
    // Piece placements for current board state
    placements: Vec<Vec<Option<usize>>>,
}

impl Board {
    // Define the constants inside the impl block
    pub const WIDTH: usize = 9;
    pub const HEIGHT: usize = 6;

    const BLANK: &str = "_";
    const WALL: &str = "X";

    const TILES: [[&'static str; Self::WIDTH]; Self::HEIGHT] = [
        ["JAN", "FEB", "MAR", "APR", "1", "2", "3", "MON", "TUE"],
        ["MAY", "4", "5", "6", "7", "8", "9", "WED", Self::BLANK],
        ["JUN", "10", "11", "12", "13", "31", "15", "THU", Self::BLANK],
        ["JUL", "16", "17", "18", "19", "20", "21", "FRI", "SAT"],
        ["AUG", "22", "23", "24", "25", "26", "27", Self::BLANK, "SUN"],
        ["SEP", "OCT", "NOV", "DEC", "28", "29", "30", "14", Self::WALL],
    ];

    pub fn new() -> Self {
        let mut grid: Vec<Vec<String>> = Vec::with_capacity(Self::HEIGHT);
        for row in Self::TILES.iter() {
            let mut row_vec: Vec<String> = Vec::with_capacity(Self::WIDTH);
            for &s in row.iter() {
                row_vec.push(s.to_string());
            }
            grid.push(row_vec);
        }

        let used_pieces = HashSet::new();
        let placements = vec![vec![None; Self::WIDTH]; Self::HEIGHT];

        Board { grid, used_pieces, placements }
    }

    fn is_tile_available(
        &self,
        row: usize, col: usize,
        target: &(&str, &str, &str)
    ) -> bool {
        // Check bounds
        if row >= Self::HEIGHT || col >= Self::WIDTH {
            return false;
        }

        // Check if the cell is a wall or already occupied
        if self.grid[row][col] == Self::WALL || self.placements[row][col].is_some() {
            return false;
        }

        // Check if the cell matches one of the target strings
        match &self.grid[row][col] {
            x if x == target.0 || x == target.1 || x == target.2 => return false,
            _ => (),
        }

        true
    }

    pub fn find_first_available(
        &self,
        target: &(&str, &str, &str)
    ) -> Option<(usize, usize)> {
        for r in 0..Self::HEIGHT {
            for c in 0..Self::WIDTH {
                if self.is_tile_available(r, c, target) {
                    return Some((r, c));
                }
            }
        }

        None
    }

    pub fn is_piece_used(&mut self, index: usize) -> bool {
        self.used_pieces.contains(&index)
    }

    pub fn all_pieces_used(&mut self, pieces: &Vec<Piece>) -> bool {
        self.used_pieces.len() == pieces.len()
    }

    fn can_place(
        &mut self,
        shape: &Vec<(i32, i32)>,
        row: usize, col: usize,
        target: &(&str, &str, &str)
    ) -> bool {
        // Check if the piece fits
        for &(dx, dy) in shape {
            let r = row as i32 + dy;
            let c = col as i32 + dx;

            // Check bounds since shapes may contain negative x coords
            if r < 0 || c < 0 {
                return false;
            }

            if !self.is_tile_available(r as usize, c as usize, target) {
                return false;
            }
        }

        true
    }

    pub fn place_piece(
        &mut self,
        index: usize,
        shape: &Vec<(i32, i32)>,
        row: usize, col: usize
    ) {
        // Place the piece
        self.used_pieces.insert(index);
        for &(dx, dy) in shape {
            let r = (row as i32 + dy) as usize;
            let c = (col as i32 + dx) as usize;
            self.placements[r][c] = Some(index);
        }
    }

    pub fn remove_piece(&mut self, index: usize) {
        self.used_pieces.remove(&index);
        for r in 0..Self::HEIGHT {
            for c in 0..Self::WIDTH {
                if let Some(piece_index) = self.placements[r][c] {
                    if piece_index == index {
                        self.placements[r][c] = None;
                    }
                }
            }
        }
    }

    pub fn print(& self) {
        for r in 0..Board::HEIGHT {
            for c in 0..Board::WIDTH {
                if let Some(piece_index) = self.placements[r][c] {
                    print!("{:2} ", piece_index);
                } else {
                    print!(" . ");
                }
            }
            println!();
        }
    }
}

fn solve_puzzle_dfs(
    board: &mut Board,
    pieces: &Vec<Piece>,
    target: &(&str, &str, &str)
) -> Option<Board> {
    // Base Case: If there are no more pieces to place, we've found a solution.
    if board.all_pieces_used(&pieces) {
        return Some(board.clone());
    }

    // Recursive Step: Find the first available spot on the board to place a piece
    if let Some((row, col)) = board.find_first_available(target) {
        for index in 0..pieces.len() {
            if board.is_piece_used(index) {
                continue;
            }

            let current_piece = &pieces[index];

            // Try all orientations of the current piece
            for shape in &current_piece.orientations {
                // Check if the piece can be placed at this spot
                if !board.can_place(shape, row, col, target) {
                    continue;
                }

                board.place_piece(index, shape, row, col);

                // Recurse with the updated board and remaining pieces
                if let Some(solved_board) = solve_puzzle_dfs(board, pieces, target) {
                    return Some(solved_board); // We found a solution!
                }

                // If the recursion failed, backtrack: remove the piece and try a different orientation/piece
                board.remove_piece(index);
            }
        }
    }

    // If we've exhausted all possibilities for the current piece,
    // this path is a dead end.
    None
}

fn main() {
    let (month, date, day) = get_target();
    println!("Target is {month} {date} {day}");

    let pieces = create_pieces();
    let mut board = Board::new();

    let solution = solve_puzzle_dfs(&mut board, &pieces, &(&month, &date, &day));

    match solution {
        Some(solved_board) => {
            println!("Solution found:");
            solved_board.print();
        },
        None => println!("No solution found."),
    }
}
