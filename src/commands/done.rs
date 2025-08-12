use crate::models::habit_list::HabitList;
use crate::utils::storage::save_data;

pub fn run_done(name: String, habit_list: &mut HabitList) {
    use chrono::Local;
    let today = Local::now().date_naive();

    if let Some(habit) = habit_list
        .habits
        .iter_mut()
        .find(|h| h.name.eq_ignore_ascii_case(&name))
    {
        if habit.completions.contains(&today) {
            println!("'{}' is already marked as done for today.", name);
        } else {
            habit.completions.push(today);
            if let Err(e) = save_data(&habit_list) {
                eprintln!("Failed to save habits: {}", e);
            } else {
                println!("Marked '{}' as done for today!", name);
            }
        }
    } else {
        eprintln!("No habit named '{}' found.", name);
    }
}
