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
    fn normalize_shape(shape: &Vec<(i32, i32)>) -> Vec<(i32, i32)> {
        if shape.is_empty() {
            return Vec::new();
        }

        let min_x = shape.iter().min_by_key(|(x, _)| x).unwrap().0;
        let min_y = shape.iter().min_by_key(|(_, y)| y).unwrap().1;

        let mut normalized: Vec<(i32, i32)> = shape.iter()
            .map(|(x, y)| (x - min_x, y - min_y))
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

pub struct Board {
    // The grid field will be of a fixed size based on the constants
    grid: Vec<Vec<String>>,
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

        Board { grid }
    }
}

fn main() {
    let (month, date, day) = get_target();
    println!("Target is {month} {date} {day}");

    let _pieces = create_pieces();
    //println!("{:#?}", _pieces);

    let _board = Board::new();
}
