//! Detection of legacy Rust symbols, which look like Itanium names.

pub(crate) fn is_rust_legacy_symbol(mut symbol: &str) -> bool {
    let llvm = ".llvm.";
    if let Some(i) = symbol.find(llvm) {
        let candidate = &symbol[i + llvm.len()..];
        if candidate
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'A'..=b'F' | b'@'))
        {
            symbol = &symbol[..i];
        }
    }
    let inner = if let Some(rest) = symbol.strip_prefix("_ZN") {
        rest
    } else if let Some(rest) = symbol.strip_prefix("ZN") {
        rest
    } else if let Some(rest) = symbol.strip_prefix("__ZN") {
        rest
    } else {
        return false;
    };
    if inner.bytes().any(|byte| byte & 0x80 != 0) {
        return false;
    }
    let bytes = inner.as_bytes();
    let Some(mut current) = bytes.first().copied() else {
        return false;
    };
    let mut pos = 1;
    while current != b'E' {
        if !current.is_ascii_digit() {
            return false;
        }
        let mut len = 0usize;
        while current.is_ascii_digit() {
            let Some(next) = len
                .checked_mul(10)
                .and_then(|len| len.checked_add((current - b'0') as usize))
            else {
                return false;
            };
            len = next;
            let Some(next) = bytes.get(pos).copied() else {
                return false;
            };
            current = next;
            pos += 1;
        }
        for _ in 0..len {
            let Some(next) = bytes.get(pos).copied() else {
                return false;
            };
            current = next;
            pos += 1;
        }
    }
    let Some(suffix) = bytes.get(pos..) else {
        return false;
    };
    suffix.is_empty() || (suffix[0] == b'.' && suffix.iter().copied().all(is_symbol_byte))
}

fn is_symbol_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric()
        || matches!(byte, 0x21..=0x2F | 0x3A..=0x40 | 0x5B..=0x60 | 0x7B..=0x7E)
}

pub(crate) fn suffix_is_legacy(suffix: &[u8]) -> bool {
    match suffix.first().copied() {
        None => true,
        Some(b'.') => suffix.iter().copied().all(is_symbol_byte),
        Some(_) => false,
    }
}
