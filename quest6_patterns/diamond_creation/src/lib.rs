pub fn get_diamond(c: char) -> Vec<String> {
    let mut res = Vec::new();
    let size = (c as u8 - b'A') as usize;

    for i in 0..=size {
        let mut line = String::new();

        for _ in 0..(size - i) {
            line.push(' ');
        }

        let letter = (b'A' + i as u8) as char;
        line.push(letter);

        if i > 0 {
            for _ in 0..(2 * i - 1) {
                line.push(' ');
            }
            line.push(letter);
        }

        for _ in 0..(size - i) {
            line.push(' ');
        }

        res.push(line);
    }

    for i in (0..size).rev() {
        res.push(res[i].clone());
    }

    res
}