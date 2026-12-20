//! Standard base64, the one copy (Sync carries file chunks in JSON frames with it; the screen
//! sends pasted bytes with it where its IPC cannot carry a raw body).

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Encodes `bytes` with padding.
pub fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for group in bytes.chunks(3) {
        let n = group
            .iter()
            .enumerate()
            .fold(0_u32, |n, (i, b)| n | (u32::from(*b) << (16 - 8 * i)));
        for i in 0..4 {
            if i <= group.len() {
                out.push(char::from(ALPHABET[((n >> (18 - 6 * i)) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Decodes padded base64 exactly: anything else (wrong length, stray characters, whitespace) is
/// `None`.
pub fn decode(text: &str) -> Option<Vec<u8>> {
    let bytes = text.as_bytes();
    if !bytes.len().is_multiple_of(4) {
        return None;
    }
    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    for (g, group) in bytes.chunks(4).enumerate() {
        let last = (g + 1) * 4 == bytes.len();
        let pad = group.iter().rev().take_while(|b| **b == b'=').count();
        if pad > 2 || (pad > 0 && !last) {
            return None;
        }
        let mut n = 0_u32;
        for (i, b) in group.iter().enumerate() {
            let v = if i >= 4 - pad {
                0
            } else {
                u32::try_from(ALPHABET.iter().position(|a| a == b)?).ok()?
            };
            n |= v << (18 - 6 * i);
        }
        for i in 0..3 - pad {
            out.push(u8::try_from((n >> (16 - 8 * i)) & 255).ok()?);
        }
    }
    Some(out)
}

/// [`decode`] for text a person's screen made: whitespace is ignored and padding is optional.
pub fn decode_lenient(text: &str) -> Option<Vec<u8>> {
    let mut clean: String = text.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    while clean.ends_with('=') {
        clean.pop();
    }
    while !clean.len().is_multiple_of(4) {
        clean.push('=');
    }
    decode(&clean)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_matches_the_standard_vectors_and_round_trips_any_bytes() {
        for (plain, coded) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(encode(plain.as_bytes()), coded);
            assert_eq!(decode(coded).unwrap(), plain.as_bytes());
        }
        let all: Vec<u8> = (0..=255).collect();
        assert_eq!(decode(&encode(&all)).unwrap(), all);
    }

    #[test]
    fn garbage_is_not_decoded() {
        for bad in ["Zg=", "Z!==", "Zg==Zg==", "=Zm9", "Zm9v\n"] {
            assert_eq!(decode(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_lenient_form_takes_whitespace_and_missing_padding_but_not_garbage() {
        assert_eq!(decode_lenient("Zm9v\nYg").unwrap(), b"foob");
        assert_eq!(decode_lenient(" Zm8= ").unwrap(), b"fo");
        assert_eq!(decode_lenient("Zg").unwrap(), b"f");
        assert_eq!(decode_lenient("").unwrap(), b"");
        for bad in ["Z", "Z!==", "Zm=9"] {
            assert_eq!(decode_lenient(bad), None, "{bad}");
        }
    }
}
