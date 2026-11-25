
// A, E, I, O, U, L, N, R, S, T	1
// D, G	2
// B, C, M, P	3
// F, H, V, W, Y	4
// K	5
// J, X	8
// Q, Z	10

pub fn score(s: &str) -> u64 {
    let mut count: u64 = 0;
    let upper = s.to_uppercase();
    for c in upper.chars() {
        match c {
            'A' | 'E' | 'I' | 'O' | 'U' | 'L' | 'N' | 'R' | 'S' | 'T' => count += 1,
            'D' | 'G' => count += 2,
            'B' | 'C' | 'M' | 'P' => count += 3,
            'F' | 'H' | 'V' | 'W' | 'Y' => count += 4,
            'K' => count += 5,
            'J' | 'X' => count += 8,
            'Q' | 'Z' => count += 10,
            _ => count+=0,
        };
    }
    count
}