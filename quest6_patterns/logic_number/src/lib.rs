pub fn number_logic(num: u32) -> bool {
    let s = num.to_string() ;
    let length = s.len() as u32;
    let mut res : u32  = 0 ; 
    for nb in s.chars() {
        match  nb.to_string().parse::<u32>(){
            Ok(num) => res+= num.pow(length),
            _ =>  return false,
        };
    }
    res == num

}