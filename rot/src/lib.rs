pub fn rotate(input: &str, key: i8) -> String {
    let mut res = String::new();

    for mut c in input.chars() {
        if c.is_ascii_uppercase() {
            let pos = (c as i32 - 'A' as i32 + key as i32).rem_euclid(26);
            c = (pos as u8 + b'A') as char;
        } else if c.is_ascii_lowercase() {
            let pos = (c as i32 - 'a' as i32 + key as i32).rem_euclid(26);
            c = (pos as u8 + b'a') as char;
        }

        res.push(c);
    }

    res
}