pub fn is_permutation(s1: &str, s2: &str) -> bool {
    if s1.len() != s2.len() {
        return false;
    }

    let mut str1: Vec<char> = s1.chars().collect();
    let mut str2: Vec<char> = s2.chars().collect();

    str1.sort();
    str2.sort();

     str1 == str2
}