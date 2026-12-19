use std::time::{SystemTime, UNIX_EPOCH};

const ALPHABET: &[u8; 32] = b"234567abcdefghijklmnopqrstuvwxyz";
const KEY_LENGTH: usize = 13;

/// Generate a 13-character base32 record key from the current time in
/// microseconds, with an optional offset for uniqueness within one batch.
pub(crate) fn tid_like_key(offset: u64) -> String {
    let micros = u64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or_default(|duration| duration.as_micros()),
    )
    .unwrap_or(u64::MAX);
    encode(micros.wrapping_add(offset))
}

fn encode(micros: u64) -> String {
    let mut value = (micros << 10) & 0x7FFF_FFFF_FFFF_FC00;
    let mut out = [0u8; KEY_LENGTH];
    for index in (0..KEY_LENGTH).rev() {
        out[index] = ALPHABET[usize::try_from(value & 31).unwrap_or(0)];
        value >>= 5;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_thirteen_base32_characters() {
        let key = encode(0);
        assert_eq!(key.len(), KEY_LENGTH);
        assert!(key.bytes().all(|ch| ALPHABET.contains(&ch)));
        assert_ne!(encode(0), encode(1));
        assert_ne!(encode(u64::MAX), encode(0));
    }

    #[test]
    fn offsets_change_the_generated_key() {
        let micros = 1_700_000_000_000_000;
        assert_eq!(encode(micros).len(), KEY_LENGTH);
        assert_ne!(encode(micros), encode(micros.wrapping_add(1)));
    }

    #[test]
    fn generates_thirteen_character_keys() {
        assert_eq!(tid_like_key(0).len(), KEY_LENGTH);
    }
}
