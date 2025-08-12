use crate::models::habit_list::HabitList;
use crate::utils::storage;

pub fn run_delete(name: String, habit_list: &mut HabitList) {
    let orig_len = habit_list.habits.len();
    habit_list
        .habits
        .retain(|h| !h.name.eq_ignore_ascii_case(&name));
    if habit_list.habits.len() < orig_len {
        if let Err(e) = storage::save_data(&habit_list) {
            eprintln!("Failed to save habits: {}", e);
        } else {
            println!("Habit '{}' deleted.", name);
        }
    } else {
        eprintln!("No habit named '{}' found.", name);
    }
}
