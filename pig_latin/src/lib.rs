pub fn pig_latin(text: &str) -> String {
    let mut result = Vec::new();

    for word in text.split_whitespace() {
        let word = word.to_lowercase();

        if "aeiou".contains(word.chars().next().unwrap()) {
            result.push(format!("{}ay", word));
            continue;
        }

        let pos = word.find(|c| "aeiou".contains(c)).unwrap_or(word.len());

        let split = if word.starts_with("squ") {
            3
        } else if word.starts_with("qu") {
            2
        } else if word.len() >= 3 && word.chars().nth(1) == Some('q') {
            3
        } else {
            pos
        };

        let (first, second) = word.split_at(split);

        result.push(format!("{}{}ay", second, first));
    }

    result.join(" ")
}