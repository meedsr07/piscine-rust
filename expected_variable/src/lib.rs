pub fn edit_distance(source: &str, target: &str) -> usize {
    let first: Vec<char> = source.chars().collect();
    let second: Vec<char> = target.chars().collect();

    let m = first.len();
    let n = second.len();

    let mut dp = vec![vec![0; n + 1]; m + 1];

    for i in 0..=m {
        dp[i][0] = i;
    }

    for j in 0..=n {
        dp[0][j] = j;
    }

    for i in 1..=m {
        for j in 1..=n {
            let cost = if first[i - 1] == second[j - 1] { 0 } else { 1 };

            let delete = dp[i - 1][j] + 1;
            let insert = dp[i][j - 1] + 1;
            let replace = dp[i - 1][j - 1] + cost;

            dp[i][j] = delete.min(insert).min(replace);
        }
    }

    dp[m][n]
}

fn is_camel_or_snake(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }

    let is_camel = s.chars().all(|c| c.is_alphanumeric()) && s.chars().next().map_or(false, |c| c.is_alphabetic());

    let is_snake = s.chars().all(|c| c.is_alphanumeric() || c == '_')&& !s.starts_with('_') && !s.ends_with('_')&& !s.contains("__");

    is_camel || is_snake
}

pub fn expected_variable(compared: &str, expected: &str) -> Option<String> {
    if !is_camel_or_snake(compared) {
        return None;
    }

    let compared = compared.to_lowercase();
    let expected = expected.to_lowercase();

    let len = expected.chars().count();
    if len == 0 {
        return None;
    }

    let dist = edit_distance(&compared, &expected);
    let alike = len.saturating_sub(dist) as f64 / len as f64 * 100.0;

    if alike > 50.0 {
        Some(format!("{}%", alike.round() as usize))
    } else {
        None
    }
}