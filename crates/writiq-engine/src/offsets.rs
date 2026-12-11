//! Conversion between `char` indices (used internally) and UTF-16 code-unit offsets
//! (used by JavaScript and the JVM at the engine boundary).

/// A precomputed index for converting char offsets to UTF-16 offsets in O(1).
pub struct Utf16Index {
    /// `prefix[i]` = number of UTF-16 code units before char `i`. Length = chars + 1.
    prefix: Vec<usize>,
}

impl Utf16Index {
    pub fn new(chars: &[char]) -> Self {
        let mut prefix = Vec::with_capacity(chars.len() + 1);
        let mut acc = 0usize;
        prefix.push(0);
        for c in chars {
            acc += c.len_utf16();
            prefix.push(acc);
        }
        Self { prefix }
    }

    /// UTF-16 offset of the char at `char_idx` (clamped to the end).
    pub fn to_utf16(&self, char_idx: usize) -> usize {
        let i = char_idx.min(self.prefix.len() - 1);
        self.prefix[i]
    }

    /// Char index for a UTF-16 offset. Offsets that land inside a surrogate pair round down.
    pub fn to_char(&self, utf16: usize) -> usize {
        match self.prefix.binary_search(&utf16) {
            Ok(i) => i,
            Err(i) => i.saturating_sub(1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_astral_characters() {
        let chars: Vec<char> = "a😀b".chars().collect();
        let idx = Utf16Index::new(&chars);
        assert_eq!(idx.to_utf16(0), 0);
        assert_eq!(idx.to_utf16(1), 1);
        assert_eq!(idx.to_utf16(2), 3);
        assert_eq!(idx.to_utf16(3), 4);
        assert_eq!(idx.to_char(3), 2);
        assert_eq!(idx.to_char(2), 1);
    }
}
