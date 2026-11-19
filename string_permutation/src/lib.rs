pub fn is_permutation(s1: &str, s2: &str) -> bool {
    if s1.len() != s2.len() {
        return false;
    }
     let str1 = s1.sort();
     let str2 = s2.sort();

     str1 == str2
}