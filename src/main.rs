use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use clap::Parser;
use rand::Rng;

/// Generate MongoDB ObjectId from datetime and vice versa
#[derive(Parser)]
#[command(name = "qmid")]
#[command(version, about, long_about = None)]
struct Cli {
    /// Datetime or ObjectId to convert
    input: Option<String>,

    /// Generate random suffix instead of zeros
    #[arg(short, long)]
    random: bool,
}

fn main() {
    let cli = Cli::parse();

    match cli.input {
        None => generate_now(),
        Some(input) => {
            if input.len() == 24 && input.chars().all(|c| c.is_ascii_hexdigit()) {
                decode_object_id(&input);
            } else {
                encode_to_object_id(&input, cli.random);
            }
        }
    }
}

fn generate_now() {
    let timestamp = Utc::now().timestamp() as u32;
    let mut rng = rand::thread_rng();
    let random_bytes: [u8; 8] = rng.gen();
    let suffix: String = random_bytes.iter().map(|b| format!("{:02x}", b)).collect();
    println!("{:08x}{}", timestamp, suffix);
}

fn parse_datetime(input: &str) -> Option<NaiveDateTime> {
    let input = input.trim_end_matches('Z');

    // Full datetime formats
    let datetime_formats = [
        "%Y%m%dT%H%M%S",
        "%Y-%m-%dT%H:%M:%S",
    ];
    for fmt in datetime_formats {
        if let Ok(dt) = NaiveDateTime::parse_from_str(input, fmt) {
            return Some(dt);
        }
    }

    // Handle partial time formats with T separator
    if let Some(t_pos) = input.find('T') {
        let date_part = &input[..t_pos];
        let time_part = &input[t_pos + 1..];

        let date = NaiveDate::parse_from_str(date_part, "%Y%m%d")
            .or_else(|_| NaiveDate::parse_from_str(date_part, "%Y-%m-%d"))
            .ok()?;

        let time = parse_partial_time(time_part)?;
        return Some(NaiveDateTime::new(date, time));
    }

    // Date-only formats
    let date_formats = ["%Y%m%d", "%Y-%m-%d"];
    for fmt in date_formats {
        if let Ok(d) = NaiveDate::parse_from_str(input, fmt) {
            return Some(NaiveDateTime::new(
                d,
                NaiveTime::from_hms_opt(0, 0, 0).unwrap(),
            ));
        }
    }

    // Concatenated format without T (YYYYMMDDHH, YYYYMMDDHHmm, YYYYMMDDHHmmss)
    if input.len() >= 10 && input.chars().all(|c| c.is_ascii_digit()) {
        let date = NaiveDate::parse_from_str(&input[..8], "%Y%m%d").ok()?;
        let time = parse_partial_time(&input[8..])?;
        return Some(NaiveDateTime::new(date, time));
    }

    None
}

fn parse_partial_time(time_str: &str) -> Option<NaiveTime> {
    let clean: String = time_str.chars().filter(|c| *c != ':').collect();

    match clean.len() {
        2 => {
            let h: u32 = clean.parse().ok()?;
            NaiveTime::from_hms_opt(h, 0, 0)
        }
        4 => {
            let h: u32 = clean[0..2].parse().ok()?;
            let m: u32 = clean[2..4].parse().ok()?;
            NaiveTime::from_hms_opt(h, m, 0)
        }
        6 => {
            let h: u32 = clean[0..2].parse().ok()?;
            let m: u32 = clean[2..4].parse().ok()?;
            let s: u32 = clean[4..6].parse().ok()?;
            NaiveTime::from_hms_opt(h, m, s)
        }
        _ => None,
    }
}

fn encode_to_object_id(input: &str, random_suffix: bool) {
    let datetime = match parse_datetime(input) {
        Some(dt) => dt,
        None => {
            eprintln!("Invalid datetime format: {}", input);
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
