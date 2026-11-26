pub fn stars(n: u32) -> String {
    let nb : u32 = 2;
    let count = nb.pow(n) as usize;
    "*".repeat(count)
}