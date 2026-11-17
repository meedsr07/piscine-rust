//  "bpp--o+er+++sskroi-++lcw";
pub fn delete_and_backspace(s: &mut String) {
    let mut res = String::new();
    let mut step1 = String::new();
    // handle -  
    for (i , c ) in s.chars().enumerate() {
        if c == '-' {
            if !step1.is_empty(){
                step1.pop() ;
            }
            continue
        }
        step1.push(c);
    } 
    // handle +  "bo+er+++sskro++lcw" 
    let mut remove = 0 ;
    for (i , c ) in step1.chars().enumerate() {
        if c == '+' {
            if i != step1.len() -1{
                remove+=1;
            }
            continue
        }
        if remove > 0 {
            remove -= 1;
            continue
        }
        res.push(c)
    }
    s.clear();
    s.push_str(&res)

}

pub fn do_operations(v: &mut [String]) {
    let mut results = Vec::new();

    for operation in v.iter() {
        results.push(calucle(operation));
    }
        v.clone_from_slice(&results);

}

fn calucle(s : &str) -> String {
    let mut res = String::new();
    if s.contains("+") {
        let part: Vec<&str> = s.split('+').collect();
        let a: i32 = part[0].parse().unwrap();
        let b: i32 = part[1].parse().unwrap();
        let sum = a + b;
        res.push_str(&sum.to_string());
    }else if s.contains('-') {
        let part: Vec<&str> = s.split('-').collect();
        let a: i32 = part[0].parse().unwrap();
        let b: i32 = part[1].parse().unwrap();
        let sub = a - b;
        res.push_str(&sub.to_string());
    }
    res
}