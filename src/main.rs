use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: qmid YYYYMMDD");
        eprintln!("Example: qmid 20251201");
        std::process::exit(1);
    }

    let date_str = &args[1];

    let date = match NaiveDate::parse_from_str(date_str, "%Y%m%d") {
        Ok(d) => d,
        Err(_) => {
            eprintln!("Invalid date format. Use YYYYMMDD (e.g., 20251201)");
            std::process::exit(1);
        }
    };

    let datetime = NaiveDateTime::new(date, NaiveTime::from_hms_opt(0, 0, 0).unwrap());
    let timestamp = datetime.and_utc().timestamp() as u32;

    // ObjectId: 4 bytes timestamp + 8 bytes zeros
    let object_id = format!("{:08x}0000000000000000", timestamp);

    println!("{}", object_id);
}
