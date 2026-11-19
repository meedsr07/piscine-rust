pub fn mean(list: &[i32]) -> f64 {
    let mut total : i32 = 0;
    for nb in list {
        total += nb
    }
    let res = total as f64 / list.len() as f64;
    res 
}

pub fn median(list: &[i32]) -> i32 {
    let mut numbers = list.to_vec();
    numbers.sort();

    let len = numbers.len();
    let middle = len / 2;

    if len % 2 == 0 {
        return mean(&numbers[middle - 1..middle + 1]) as i32;
    }

    numbers[middle]
}

use std::collections::HashMap;

pub fn mode(list: &[i32]) -> i32 {
    let mut map = HashMap::new();
    for &nb in list {
        *map.entry(nb).or_insert(0) += 1;
    }

    map.iter().max_by_key(|&(_, count)| count).map(|(&key, _)| key).unwrap_or(0)
}