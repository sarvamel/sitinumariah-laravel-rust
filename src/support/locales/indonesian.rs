use super::LocaleWords;

/// Indonesian word provider.
pub struct Indonesian;

/// Shared Indonesian provider.
pub static INDONESIAN: Indonesian = Indonesian;

const DIGITS: [&str; 10] = [
    "nol", "satu", "dua", "tiga", "empat", "lima", "enam", "tujuh", "delapan", "sembilan",
];

const SCALES: [&str; 7] = ["", "ribu", "juta", "miliar", "triliun", "kuadriliun", "kuantiliun"];

impl LocaleWords for Indonesian {
    fn zero_word(&self) -> &'static str {
        "nol"
    }

    fn minus_word(&self) -> &'static str {
        "minus"
    }

    fn decimal_word(&self) -> &'static str {
        "koma"
    }

    fn digit_word(&self, digit: u8) -> &'static str {
        DIGITS.get(usize::from(digit)).copied().unwrap_or("nol")
    }

    fn scale_word(&self, group_index: usize) -> &'static str {
        SCALES.get(group_index).copied().unwrap_or("")
    }

    fn below_thousand_word(&self, value: u16) -> String {
        let mut parts: Vec<String> = Vec::new();
        let hundreds = value / 100;
        let rest = value % 100;

        if hundreds == 1 {
            parts.push("seratus".to_string());
        } else if hundreds > 0 {
            parts.push(format!(
                "{} ratus",
                self.digit_word(u8::try_from(hundreds).unwrap_or(0))
            ));
        }

        if (10..=19).contains(&rest) {
            match rest {
                10 => parts.push("sepuluh".to_string()),
                11 => parts.push("sebelas".to_string()),
                _ => parts.push(format!(
                    "{} belas",
                    self.digit_word(u8::try_from(rest - 10).unwrap_or(0))
                )),
            }
        } else {
            let tens = rest / 10;
            let ones = rest % 10;
            if tens > 0 {
                parts.push(format!("{} puluh", self.digit_word(u8::try_from(tens).unwrap_or(0))));
            }
            if ones > 0 {
                parts.push(self.digit_word(u8::try_from(ones).unwrap_or(0)).to_string());
            }
        }

        parts.join(" ")
    }

    fn group_word(&self, value: u16, group_index: usize) -> String {
        if value == 1 && group_index == 1 {
            return "seribu".to_string();
        }

        let base = self.below_thousand_word(value);
        let scale = self.scale_word(group_index);
        if scale.is_empty() {
            base
        } else {
            format!("{base} {scale}")
        }
    }
}
