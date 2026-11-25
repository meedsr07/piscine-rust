pub fn talking(text: &str) -> &str {
    let clear = text.trim();
    let chars : Vec<char> = clear.chars().collect();

    if text.is_empty() {
        return "Just say something!";
    }else if text.to_uppercase() == text  && chars[text.len() - 1]  == '?' {
        return "Quiet, I am thinking!";
    }else if text.to_uppercase() == text  {
            return "There is no need to yell, calm down!";
    }else if text.to_uppercase() != text  && chars[text.len() - 1]  == '?' {
        return "Sure.";
    }
    return "Interesting"
}
    