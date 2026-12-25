pub const fn table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut index = 0;
    while index < 256 {
        let mut value = index as u32;
        let mut bit = 0;
        while bit < 8 {
            value = if value & 1 == 1 { 0xedb8_8320 ^ (value >> 1) } else { value >> 1 };
            bit += 1;
        }
        table[index] = value;
        index += 1;
    }
    table
}

static TABLE: [u32; 256] = table();

pub fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0, |crc, byte| {
        TABLE[usize::from(crc as u8 ^ byte)] ^ (crc >> 8)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe fn read_all(start: *const u8, length: usize) -> u32 {
        crc32(unsafe { std::slice::from_raw_parts(start, length) })
    }

    #[test]
    fn known_value() {
        let text = "123456789";
        assert_eq!(unsafe { read_all(text.as_ptr(), text.len()) }, 0xcbf4_3926);
    }
}
