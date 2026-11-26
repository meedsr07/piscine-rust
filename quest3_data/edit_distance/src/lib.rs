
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
            let cost = if first[i - 1] == second[j - 1] {
                0
            } else {
                1
            };

            let delete = dp[i - 1][j] + 1;
            let insert = dp[i][j - 1] + 1;
            let replace = dp[i - 1][j - 1] + cost;

            dp[i][j] = delete.min(insert).min(replace);
        }
    }

    dp[m][n]
}