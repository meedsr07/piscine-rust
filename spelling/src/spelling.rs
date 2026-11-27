fn under_20(n: u64) -> &'static str {
    match n {
        1 => "one",
        2 => "two",
        3 => "three",
        4 => "four",
        5 => "five",
        6 => "six",
        7 => "seven",
        8 => "eight",
        9 => "nine",
        10 => "ten",
        11 => "eleven",
        12 => "twelve",
        13 => "thirteen",
        14 => "fourteen",
        15 => "fifteen",
        16 => "sixteen",
        17 => "seventeen",
        18 => "eighteen",
        19 => "nineteen",
        _ => "",
    }
}

fn tens(n: u64) -> &'static str {
    match n {
        2 => "twenty",
        3 => "thirty",
        4 => "forty",
        5 => "fifty",
        6 => "sixty",
        7 => "seventy",
        8 => "eighty",
        9 => "ninety",
        _ => "",
    }
}

pub fn spell(n: u64) -> String {
    if n == 0 {
        return "zero".to_string();
    }

    if n < 20 {
        return under_20(n).to_string();
    }

    if n < 100 {
        let t = tens(n / 10);
        let u = n % 10;

        if u == 0 {
            return t.to_string();
        }

        return format!("{}-{}", t, under_20(u));
    }

    if n < 1000 {
        let h = under_20(n / 100);
        let r = n % 100;

        if r == 0 {
            return format!("{} hundred", h);
        }

        return format!("{} hundred {}", h, spell(r));
    }

    if n < 1000000 {
        let thousands = spell(n / 1000);
        let remainder = n % 1000;

        if remainder == 0 {
            return format!("{} thousand", thousands);
        }

        return format!("{} thousand {}", thousands, spell(remainder));
    }

    "one million".to_string()
}