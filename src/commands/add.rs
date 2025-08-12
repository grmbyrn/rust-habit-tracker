use crate::models::{habit::Habit, habit_list::HabitList};
use crate::utils::storage::save_data;

pub fn run_add(name: String, habit_list: &mut HabitList) {
    if habit_list.habits.iter().any(|h| h.name.eq_ignore_ascii_case(&name)) {
        eprintln!("A habit named '{}' already exists.", name);
    } else {
        let habit = Habit::new(name.clone());
        habit_list.habits.push(habit);
        if let Err(e) = save_data(&habit_list) {
            eprintln!("Failed to save habits: {}", e);
        } else {
            println!("Habit '{}' added!", name);
        }
    }
}