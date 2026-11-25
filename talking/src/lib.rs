pub fn talking(text: &str) -> &str {
    let clear = text.trim();

    if clear.is_empty() {
        return "Just say something!";
    }

    let is_question = clear.ends_with('?');
    let is_yelling = clear.to_uppercase() == clear && clear.to_lowercase() != clear;

    if is_yelling && is_question {
        return "Quiet, I am thinking!";
    } else if is_yelling {
        return "There is no need to yell, calm down!";
    } else if is_question {
        return "Sure.";
    }

    "Interesting"
}