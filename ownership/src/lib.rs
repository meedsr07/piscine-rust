/* first_subword(helloWorld) = hello
first_subword(snake_case) = snake
first_subword(CamelCase) = Camel
first_subword(just) = just
 */

pub fn first_subword(mut s: String) -> String {
    let mut res = String::new() ;
    for (i , c) in s.chars().enumerate() {
        if i > 0 && (c.is_uppercase() || c =='_') {
            break 
        }
        res.push(c)
    }
    res
}