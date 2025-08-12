use std::fs::{File, OpenOptions};
use std::io::{self, BufReader, BufWriter};
use std::path::PathBuf;
use dirs::home_dir;
use serde::{Serialize, de::DeserializeOwned};

const HABITS_FILE: &str = "habits.json";

fn get_habits_path() -> PathBuf {
    let mut path = home_dir().expect("Could not find home directory");
    path.push(HABITS_FILE);
    path
}

pub fn load_data<T: DeserializeOwned + Default>() -> io::Result<T> {
    let path = get_habits_path();
    if !path.exists() {
        return Ok(T::default());
    }
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let data = serde_json::from_reader(reader).unwrap_or_else(|_| T::default());
    Ok(data)
}

pub fn save_data<T: Serialize>(data: &T) -> io::Result<()> {
    let path = get_habits_path();
    let file = OpenOptions::new().write(true).create(true).truncate(true).open(path)?;
    let writer = BufWriter::new(file);
    serde_json::to_writer_pretty(writer, data)?;
    Ok(())
}