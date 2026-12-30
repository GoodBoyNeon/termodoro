use chrono::NaiveDate;
use std::collections::HashMap;
use std::io::Write;
use std::{fs, io, path::PathBuf};

const PATH: &str = "termodoro/sessions.csv";

fn data_file() -> io::Result<PathBuf> {
    let dir = dirs::data_dir()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no data directory"))?;

    Ok(dir.join(PATH))
}

pub fn save_session(date: NaiveDate, minutes: u64) -> io::Result<()> {
    let path = data_file()?;

    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }

    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;

    writeln!(file, "{date},{minutes}")
}

pub fn load_sessions() -> HashMap<NaiveDate, u64> {
    let mut days = HashMap::new();

    let Ok(text) = data_file().and_then(fs::read_to_string) else {
        return days;
    };

    for line in text.lines() {
        let Some((date, minutes)) = line.split_once(',') else {
            continue;
        };
        if let (Ok(date), Ok(minutes)) = (date.parse::<NaiveDate>(), minutes.parse::<u64>()) {
            *days.entry(date).or_insert(0) += minutes;
        }
    }

    days
}
