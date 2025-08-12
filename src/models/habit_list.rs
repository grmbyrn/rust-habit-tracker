use serde::{Serialize, Deserialize};
use crate::models::habit::Habit;

#[derive(Serialize, Deserialize, Debug, Default, Clone)]
pub struct HabitList {
    pub habits: Vec<Habit>,
}