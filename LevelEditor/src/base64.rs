//! Standard base64.

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// The result has padding.
pub fn encode(data: &[u8]) -> String {
    let mut text = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let byte = |i: usize| chunk.get(i).copied().unwrap_or(0) as u32;
        let group = byte(0) << 16 | byte(1) << 8 | byte(2);
        for i in 0..4 {
            if i <= chunk.len() {
                text.push(ALPHABET[(group >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                text.push('=');
            }
        }
    }
    text
}

/// Ignores spaces and line breaks; the padding is optional.
pub fn decode(text: &str) -> Result<Vec<u8>, String> {
    let symbols: Vec<char> = text.chars().filter(|c| !c.is_whitespace()).collect();
    let padding = symbols.iter().rev().take_while(|&&c| c == '=').count();
    let symbols = &symbols[..symbols.len() - padding];
    if padding > 2 || symbols.len() % 4 == 1 || (padding > 0 && padding != 4 - symbols.len() % 4) {
        return Err("The base64 text is not complete.".to_string());
    }
    let mut data = Vec::with_capacity(symbols.len() * 3 / 4);
    let (mut group, mut bits) = (0u32, 0);
    for &symbol in symbols {
        let value = ALPHABET
            .iter()
            .position(|&a| a as char == symbol)
            .ok_or_else(|| format!("'{symbol}' is not a base64 character."))?;
        group = (group << 6 | value as u32) & 0xFFFF;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            data.push((group >> bits) as u8);
        }
    }
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test vectors from RFC 4648, plus the last two symbols of the alphabet.
    #[test]
    fn vectors() {
        let vectors: [(&[u8], &str); 8] = [
            (b"", ""), (b"f", "Zg=="), (b"fo", "Zm8="), (b"foo", "Zm9v"), (b"foob", "Zm9vYg=="),
            (b"fooba", "Zm9vYmE="), (b"foobar", "Zm9vYmFy"), (&[0xFB, 0xFF], "+/8="),
        ];
        for (data, text) in vectors {
            assert_eq!(encode(data), text);
            assert_eq!(decode(text).unwrap(), data);
            assert_eq!(decode(text.trim_end_matches('=')).unwrap(), data);
        }
        assert_eq!(decode(" Zm9v\r\n YmFy\n").unwrap(), b"foobar");
    }

    #[test]
    fn invalid_text() {
        for text in ["Z", "Zg=", "Zm9v=", "Zg===", "====", "Zm9vY", "Zm-v", "Z=g=", "ăâîș"] {
            assert!(decode(text).is_err(), "{text}");
        }
    }
}
