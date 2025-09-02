use std::io;

fn sanitize_string(s: &mut String) -> String {
    s.retain(|c| !c.is_whitespace());

    s.to_uppercase()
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

    let month = sanitize_string(&mut in_month);
    let date = sanitize_string(&mut in_date);
    let day = sanitize_string(&mut in_day);

    (month, date, day)
}

fn main() {
    let (month, date, day) = get_target();
    println!("Target is {month} {date} {day}");
}
