#[derive(Debug, PartialEq)]
pub struct CipherError {
    pub expected : String , 
}

pub fn cipher(original: &str, ciphered: &str) -> Result<(), CipherError> {
    let mut res = String::new();
    for c in original.chars() {
    if c.is_ascii_lowercase() {
            let cipher = (b'z' - (c as u8 - b'a')) as char;
            res.push(cipher);
        } else if c.is_ascii_uppercase() {
            let cipher = (b'Z' - (c as u8 - b'A')) as char;
            res.push(cipher);
        } else {
            res.push(c);
        }
    }

    if ciphered == res {
        Ok(())
    } else {
        Err(CipherError { expected: res })
    }

}