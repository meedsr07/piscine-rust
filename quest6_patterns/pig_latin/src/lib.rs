pub fn pig_latin(text: &str) -> String {
    let mut res = String::new();
    let mut word = String::new();

    for c in text.chars() {
        if c.is_whitespace() {
            if !word.is_empty() {
                res.push_str(&convert_word(&word));
                word.clear();
            }
            res.push(c);
        } else {
            word.push(c);
        }
    }

    if !word.is_empty() {
        res.push_str(&convert_word(&word));
    }

    res
}

fn convert_word(word: &str) -> String {
    let chars: Vec<char> = word.chars().collect();
    let mut res = String::new();
    let mut index = 0;

    if "aeiou".contains(chars[0]) {
        res.push_str(word);
    } else {
        for i in 0..chars.len() {
            if i + 2 < chars.len()
                && chars[i + 1] == 'q'
                && chars[i + 2] == 'u'
            {
                index = i + 3;
                break;
            }

            if "aeiou".contains(chars[i]) {
                index = i;
                break;
            }
        }

        for i in index..chars.len() {
            res.push(chars[i]);
        }

        for i in 0..index {
            res.push(chars[i]);
        }
    }

    res.push_str("ay");
    res
}