use chrono::NaiveDate;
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
