// " 'is2' 'Thi1s' 'T4est' '3a' "   ->  This is a Test
pub fn arrange_phrase(phrase: &str) -> String {
    let mut res = String::new() ;
    let words = phrase.split_whitespace();
    let mut arr: Vec<(usize, String)> = Vec::new();
    for word in words {
        arr.push(arrange(word));
    }
    // sort 
    arr.sort_by_key(|item| item.0);

    for word in arr {
        res.push_str(&word.1);
        res.push(' ')
    }
    res.trim().to_string()
}



fn arrange(s : &str) -> (usize , String) {
    let mut indexstr = String::new() ;
    let mut word = String::new();
    for c in s.chars() {
        if c.is_ascii_digit() {
            indexstr.push(c);
            continue
        }
        word.push(c);
    }
    let index: usize = indexstr.parse().unwrap_or(0);
    (index , word)
}