pub fn capitalize_first(input: &str) -> String {
    let words = input.split_whitespace() ;
    let mut res = String::new();
    let mut first = true;
    for word in words {
        for mut c in word.chars() {
            if first  {
                if !c.is_ascii_uppercase() {
                    c = c.to_ascii_uppercase();
                    res.push(c);
                    first = false;
                    continue
                }
            }
            res.push(c);
        }
        res.push(' ')
    }
    res.trim().to_string()
}

pub fn title_case(s: &str) -> String {wwwwwww
    let mut result = String::new();
    let mut capitalize = true;

    for c in s.chars() {
        if c.is_whitespace() {
            result.push(c);
            capitalize = true;
        } else if capitalize {
            result.push(c.to_ascii_uppercase());
            capitalize = false;
        } else {
            result.push(c);
        }
    }

    result
}

pub fn change_case(input: &str) -> String {
    let words = input.split_whitespace();
    let mut res = String::new();

    for word in words {
        for mut c in word.chars() {
            if c.is_ascii_uppercase() {
                c = c.to_ascii_lowercase();
            } else if c.is_ascii_lowercase() {
                c = c.to_ascii_uppercase();
            }

            res.push(c);
        }
        res.push(' ');
    }

    res.trim().to_string()
}
