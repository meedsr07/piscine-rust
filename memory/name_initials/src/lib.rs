pub fn initials(names: Vec<&str>) -> Vec<String> {
    let mut res : Vec<String> = Vec::new() ;
    for name in names {
        res.push(first_char(name))
    }
    res
}

fn first_char(name : &str) -> String {
    let mut res = String::new() ;
    let parts = name.split_whitespace();
    for part in parts {
        let mut first = true ;
        for c in part.chars() {
            if first {
             res.push(c);
             res.push('.');
            res.push(' ');
             first = false;
            }
        }
    }
    res.trim().to_string()
}