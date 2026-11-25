pub fn is_pangram(s: &str) -> bool {
    let lower = s.to_lowercase() ;
    let mut  res = String::new() ;
    for c in lower.chars() {
        if c.is_ascii_alphabetic()&& !res.contains(c) {
            res.push(c);
        }
    }
    res.len() == 26 
}