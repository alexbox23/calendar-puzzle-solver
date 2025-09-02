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

fn main() {
    let (month, date, day) = get_target();
    println!("Target is {month} {date} {day}");
}
