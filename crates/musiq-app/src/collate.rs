//! Sorting by the Azerbaijani alphabet (docs/pages.md §10).

const ALPHABET: &str = "abcçdeəfgğhxıijkqlmnoöprsştuüvwyz";
/// Letters come after digits and symbols, other alphabets after the letters.
const LETTERS: u32 = 0x20_0000;
const OTHER: u32 = 0x40_0000;

/// Comparison key: case-insensitive, `I` → `ı`, `İ` → `i`.
pub fn key(text: &str) -> Vec<u32> {
    text.chars()
        .map(|c| {
            let c = match c {
                'I' => 'ı',
                'İ' => 'i',
                c => c.to_lowercase().next().unwrap_or(c),
            };
            match ALPHABET.chars().position(|a| a == c) {
                Some(index) => LETTERS + index as u32,
                None if c.is_alphabetic() => OTHER + c as u32,
                None => c as u32,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::key;

    #[test]
    fn azerbaijani_order() {
        let sorted = [
            "1 gün", "ada", "cəm", "çay", "ev", "əl", "fil", "gül", "ğ", "xal", "Işıq", "İpək",
            "jalə", "kal", "qala", "lal", "zər", "Ω",
        ];
        let mut mixed = sorted;
        mixed.reverse();
        mixed.sort_by_key(|s| key(s));
        assert_eq!(mixed, sorted);
        assert_eq!(key("IİƏ"), key("ıiə"));
    }
}
