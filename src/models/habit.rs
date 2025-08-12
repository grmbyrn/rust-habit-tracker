use serde::{Serialize, Deserialize};
use chrono::NaiveDate;
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Habit {
    pub id: Uuid,
    pub name: String,
    pub completions: Vec<NaiveDate>, // Dates when the habit was completed
}

impl Habit {
    pub fn new(name: String) -> Self {
        Habit {
            id: Uuid::new_v4(),
            name,
            completions: Vec::new(),
        }
    }
}