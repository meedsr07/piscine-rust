pub fn scytale_cipher(message: &str, i: usize) -> String {
    if message.is_empty() || i == 0 {
        return String::new();
    }

    let chars: Vec<char> = message.chars().collect();
    let mut res: Vec<Vec<char>> = Vec::new();

    for chunk in chars.chunks(i) {
        let mut part = chunk.to_vec();

        while part.len() < i {
            part.push(' ');
        }

        res.push(part);
    }

    let mut result = String::new();

    for col in 0..i {
        for part in &res {
            result.push(part[col]);
        }
    }

    result.trim().to_string()
}