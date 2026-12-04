use std::collections::HashMap;
use chrono::{DateTime, Datelike, Utc};

pub fn commits_per_author(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut commits = HashMap::new();

    for commit in data.members() {
        if let Some(author) = commit["author"]["login"].as_str() {
            *commits.entry(author.to_string()).or_insert(0) += 1;
        }
    }

    commits
}

pub fn commits_per_week(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut commits = HashMap::new();

    for commit in data.members() {
        if let Some(date) = commit["commit"]["author"]["date"].as_str() {
            if let Ok(datetime) = DateTime::parse_from_rfc3339(date) {
                let year = datetime.year();
                let week = datetime.iso_week().week();

                let key = format!("{}-W{}", year, week);

                *commits.entry(key).or_insert(0) += 1;
            }
        }
    }

    commits
}