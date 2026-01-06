use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use rand::Rng;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_usage();
        std::process::exit(1);
    }

    let mut random_suffix = false;
    let mut input = &args[1];

    if args[1] == "-r" {
        if args.len() < 3 {
            print_usage();
            std::process::exit(1);
        }
        random_suffix = true;
        input = &args[2];
    }

    // Check if input is an ObjectId (24 hex chars)
    if input.len() == 24 && input.chars().all(|c| c.is_ascii_hexdigit()) {
        decode_object_id(input);
    } else {
        encode_to_object_id(input, random_suffix);
    }
}

fn print_usage() {
    eprintln!("Usage:");
    eprintln!("  qmid YYYYMMDD          Generate ObjectId with zeros");
    eprintln!("  qmid -r YYYYMMDD       Generate ObjectId with random suffix");
    eprintln!("  qmid <ObjectId>        Decode ObjectId to ISO timestamp");
    eprintln!();
    eprintln!("Examples:");
    eprintln!("  qmid 20251201");
    eprintln!("  qmid -r 20251201");
    eprintln!("  qmid 692cda800000000000000000");
}

fn encode_to_object_id(date_str: &str, random_suffix: bool) {
    let date = match NaiveDate::parse_from_str(date_str, "%Y%m%d") {
        Ok(d) => d,
        Err(_) => {
            eprintln!("Invalid date format. Use YYYYMMDD (e.g., 20251201)");
            std::process::exit(1);
        }
    };

    let datetime = NaiveDateTime::new(date, NaiveTime::from_hms_opt(0, 0, 0).unwrap());
    let timestamp = datetime.and_utc().timestamp() as u32;

    let suffix = if random_suffix {
        let mut rng = rand::thread_rng();
        let random_bytes: [u8; 8] = rng.gen();
        random_bytes.iter().map(|b| format!("{:02x}", b)).collect()
    } else {
        "0000000000000000".to_string()
    };

    println!("{:08x}{}", timestamp, suffix);
}

fn decode_object_id(object_id: &str) {
    let timestamp_hex = &object_id[0..8];
    let timestamp = match u32::from_str_radix(timestamp_hex, 16) {
        Ok(t) => t,
        Err(_) => {
            eprintln!("Invalid ObjectId");
            std::process::exit(1);
        }
    };

    let datetime: DateTime<Utc> =
        DateTime::from_timestamp(timestamp as i64, 0).expect("Invalid timestamp");

    println!("{}", datetime.format("%Y-%m-%dT%H:%M:%SZ"));
}
