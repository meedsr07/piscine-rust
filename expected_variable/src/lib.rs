use convert_case::{Case, Casing};

pub fn edit_distance(source: &str, target: &str) -> usize {
    let first: Vec<char> = source.chars().collect();
    let second: Vec<char> = target.chars().collect();

    let m = first.len();
    let n = second.len();

    let mut dp = vec![vec![0; n + 1]; m + 1];

    // Initialize first column (deletions)
    for i in 0..=m {
        dp[i][0] = i;
    }

    // Initialize first row (insertions)
    for j in 0..=n {
        dp[0][j] = j;
    }

    // Calculate minimum edit distance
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

pub fn expected_variable(compared: &str, expected: &str) -> Option<String> {
    if compared.is_empty()|| expected.is_empty()|| compared.contains(' ')|| compared.contains('-'){
        return None;
    }

    let compared_lower = compared.to_lowercase();
    let is_snake = compared_lower == compared.to_case(Case::Snake);
    let is_camel = compared_lower == compared.to_case(Case::Camel).to_lowercase();

    if !is_snake && !is_camel {
        return None;
    }

    let dist = edit_distance(&compared_lower, &expected.to_lowercase());

    if dist >= expected.len() {
        return None;
    }

    let alikeness =(((expected.len() - dist) as f64 / expected.len() as f64) * 100.0).round() as usize;

    if alikeness > 50 {
        Some(format!("{}%", alikeness))
    } else {
        None
    }
}