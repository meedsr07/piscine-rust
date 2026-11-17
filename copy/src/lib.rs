pub fn nbr_function(c: i32) -> (i32, f64, f64) {
    let f = c as f64 ;
    let e = f.exp();
    let ln = (f.abs()).ln();
    (c , e , ln)
}

pub fn str_function(a: String) -> (String, String) {
    let nums = a.split(" ");
    let mut res = String::new();
    for nbstr in nums {
        let nb : i32 =  nbstr.parse().unwrap();
        let f = nb as f64 ;
        let e = f.exp() ;        
        res.push_str(&e.to_string());
        res.push(' ');
    }
    (a , res.trim().to_string())
    
}

pub fn vec_function(b: Vec<i32>) -> (Vec<i32>, Vec<f64>) {
    let mut res : Vec<f64> = Vec::new() ;
    for nb in &b {
        let f = *nb as f64; 
        let e = f.exp() ;
        let ln = (f.abs()).ln();
        res.push(ln) 
    }
    (b , res)
}