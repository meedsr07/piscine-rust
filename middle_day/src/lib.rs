use chrono::{NaiveDate, Weekday};
use chrono::Datelike;
pub fn middle_day(year: i32) -> Option<Weekday> {
    let date = NaiveDate::from_yo_opt(year, 183)?;
    if date.leap_year() {
        None
    } else {
        Some(date.weekday())
    }
}