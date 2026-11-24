use std::num::ParseFloatError;
use std::collections::HashMap;
pub struct Flag {
    pub short_hand: String,
    pub long_hand: String,
    pub desc: String,
}

impl Flag {
    pub fn opt_flag(name: &str, d: &str) -> Self {
        let short = format!("-{}" ,name.chars().next().unwrap());       
        let long = format!("--{}" , name);    
        Self {
            short_hand : short,
            long_hand : long,
            desc : d.to_string(),
        }   
    }
}

pub type Callback = fn(&str, &str) -> Result<String, ParseFloatError>;

pub struct FlagsHandler {
    pub flags: HashMap<String, Callback>,
}

impl FlagsHandler {
    pub fn add_flag(&mut self, flag: Flag, func: Callback) {
         self.flags.insert(flag.short_hand , func);   
         self.flags.insert(flag.long_hand , func);   
    }
    pub fn exec_func(&self, input: &str, argv: &[&str]) -> Result<String, String> {
        let func = self.flags.get(input).ok_or_else(|| "invalid flag".to_string())?;

        let nb1 = argv[0];
        let nb2 = argv[1];
        func(nb1, nb2).map_err(|e| e.to_string())
    }
}

pub fn div(a: &str, b: &str) -> Result<String, ParseFloatError> {
    let x: f64 = a.parse()?;
    let y: f64 = b.parse()?;
    Ok((x / y).to_string())
}

pub fn rem(a: &str, b: &str) -> Result<String, ParseFloatError> {
    let x: f64 = a.parse()?;
    let y: f64 = b.parse()?;
    Ok((x % y).to_string())
}