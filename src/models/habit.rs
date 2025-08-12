use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_habit() {
        let habit = Habit::new("Test".to_string());
        assert_eq!(habit.name, "Test");
        assert!(habit.completions.is_empty());
    }

    #[test]
    fn test_mark_done() {
        let mut habit = Habit::new("Test".to_string());
        let today = chrono::Local::now().date_naive();
        habit.completions.push(today);
        assert!(habit.completions.contains(&today));
    }
}
