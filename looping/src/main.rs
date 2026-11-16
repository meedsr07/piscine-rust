use std::io;
pub fn main() {
    let riddle = "I am the beginning of the end, and the end of time and space. I am essential to creation, and I surround every place. What am I?";
    let mut count = 0;

    loop {
        println!("{}", riddle);
        let mut answer = String::new();
        io::stdin().read_line(&mut answer);
        count+=1;
        if answer.trim() == "The letter e" {
            println!("Number of trials: {}" , count);
            break
        }

    }
}
