use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use rand::Rng;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        // No args: generate ObjectId with current time + random suffix
        generate_now();
        return;
    }

    let mut random_suffix = false;
    let mut input = &args[1];

    if args[1] == "-h" || args[1] == "--help" {
        print_usage();
        std::process::exit(0);
    }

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

fn generate_now() {
    let timestamp = Utc::now().timestamp() as u32;
    let mut rng = rand::thread_rng();
    let random_bytes: [u8; 8] = rng.gen();
    let suffix: String = random_bytes.iter().map(|b| format!("{:02x}", b)).collect();
    println!("{:08x}{}", timestamp, suffix);
}

fn print_usage() {
    eprintln!("Usage:");
    eprintln!("  qmid                   Generate ObjectId with current time + random");
    eprintln!("  qmid <datetime>        Generate ObjectId from datetime");
    eprintln!("  qmid -r <datetime>     Generate ObjectId with random suffix");
    eprintln!("  qmid <ObjectId>        Decode ObjectId to ISO timestamp");
    eprintln!();
    eprintln!("Supported datetime formats:");
    eprintln!("  20251201               Date only (compact)");
    eprintln!("  20251201T143000        Date + time (compact)");
    eprintln!("  2025-12-01             ISO date");
    eprintln!("  2025-12-01T14:30:00    ISO datetime");
    eprintln!("  2025-12-01T14:30:00Z   ISO datetime with Z");
    eprintln!();
    eprintln!("Examples:");
    eprintln!("  qmid 20251201");
    eprintln!("  qmid -r 2025-12-01T14:30:00");
    eprintln!("  qmid 692cda800000000000000000");
}

fn parse_datetime(input: &str) -> Option<NaiveDateTime> {
    // Try various formats in order of specificity
    let formats = [
        // Compact formats
        "%Y%m%dT%H%M%S",      // 20251201T143000
        "%Y%m%dT%H%M",        // 20251201T1430
        "%Y%m%d",             // 20251201
        // ISO formats
        "%Y-%m-%dT%H:%M:%S",  // 2025-12-01T14:30:00
        "%Y-%m-%dT%H:%M",     // 2025-12-01T14:30
        "%Y-%m-%d",           // 2025-12-01
    ];

    // Remove trailing 'Z' if present (treat as UTC)
    let input = input.trim_end_matches('Z');

    for fmt in formats {
        if let Ok(dt) = NaiveDateTime::parse_from_str(input, fmt) {
            return Some(dt);
        }
    }

    // Try date-only formats and add midnight time
    let date_formats = ["%Y%m%d", "%Y-%m-%d"];
    for fmt in date_formats {
        if let Ok(d) = NaiveDate::parse_from_str(input, fmt) {
            return Some(NaiveDateTime::new(
                d,
                NaiveTime::from_hms_opt(0, 0, 0).unwrap(),
            ));
        }
    }

    None
}

fn encode_to_object_id(input: &str, random_suffix: bool) {
    let datetime = match parse_datetime(input) {
        Some(dt) => dt,
        None => {
            eprintln!("Invalid datetime format: {}", input);
            eprintln!();
            eprintln!("Run 'qmid' without arguments to see supported formats.");
            std::process::exit(1);
        }
    };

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
