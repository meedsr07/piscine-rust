pub fn parse_into_boxed(s: String) -> Vec<Box<u32>> {
   let mut res : Vec<Box<u32>> = Vec::new();
   let  numberlist = s.split_whitespace();
   for number in numberlist {
        if number.ends_with("k") {
            let num = number.strip_suffix("k").unwrap();
            match num.parse::<f32>() {
                Ok(num) =>  {
                    let nbr : u32 = (num * 1000.0) as u32;
                    res.push(Box::new(nbr)) ;
                },
                Err(_) => continue, 
            };
        }else {
            match number.parse::<f32>(){
                Ok(num) => {
                    res.push(Box::new(num  as u32));
                },
                Err(_) => continue, 
            };
        }
   }
   res 
}

pub fn into_unboxed(a: Vec<Box<u32>>) -> Vec<u32> {
    let mut res :  Vec<u32> = Vec::new();
    for num in a {
        res.push(*num);
    }
    res
}
