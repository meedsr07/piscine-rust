pub fn search(array: &[i32], key: i32) -> Option<usize> {
    let mut indx : usize = 0;
    let mut find = false ;
    for (i , &nb) in array.iter().enumerate() {
        if nb == key {
            indx = i;
            find = true ;
        }
    }
    if !find {
        return None
    }
    Some(indx)
}