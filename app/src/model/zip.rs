//! Minimal ZIP writer: stored entries only (method 0), no compression, no
//! ZIP64. Just enough to package a DOCX.

pub(crate) struct ZipWriter {
    buf: Vec<u8>,
    entries: Vec<EntryMeta>,
}

struct EntryMeta {
    name: String,
    crc: u32,
    size: u32,
    local_offset: u32,
}

impl ZipWriter {
    pub(crate) fn new() -> Self {
        Self {
            buf: Vec::new(),
            entries: Vec::new(),
        }
    }

    pub(crate) fn add(&mut self, name: &str, data: &[u8]) {
        debug_assert!(!name.is_empty(), "zip entry name must not be empty");
        let crc = crc32(data);
        let size = data.len() as u32;
        let local_offset = self.buf.len() as u32;

        // Local file header.
        self.buf.extend_from_slice(&0x04034b50u32.to_le_bytes());
        self.buf.extend_from_slice(&20u16.to_le_bytes()); // version needed
        self.buf.extend_from_slice(&0x0800u16.to_le_bytes()); // flags (UTF-8)
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // method 0
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // mod time
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // mod date
        self.buf.extend_from_slice(&crc.to_le_bytes());
        self.buf.extend_from_slice(&size.to_le_bytes()); // compressed size
        self.buf.extend_from_slice(&size.to_le_bytes()); // uncompressed size
        let name_bytes = name.as_bytes();
        self.buf
            .extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // extra length
        self.buf.extend_from_slice(name_bytes);
        self.buf.extend_from_slice(data);

        self.entries.push(EntryMeta {
            name: name.to_string(),
            crc,
            size,
            local_offset,
        });
    }

    pub(crate) fn finish(self) -> Vec<u8> {
        let mut buf = self.buf;
        let central_offset = buf.len() as u32;
        for entry in &self.entries {
            buf.extend_from_slice(&0x02014b50u32.to_le_bytes());
            buf.extend_from_slice(&20u16.to_le_bytes()); // version made by
            buf.extend_from_slice(&20u16.to_le_bytes()); // version needed
            buf.extend_from_slice(&0x0800u16.to_le_bytes()); // flags
            buf.extend_from_slice(&0u16.to_le_bytes()); // method
            buf.extend_from_slice(&0u16.to_le_bytes()); // mod time
            buf.extend_from_slice(&0u16.to_le_bytes()); // mod date
            buf.extend_from_slice(&entry.crc.to_le_bytes());
            buf.extend_from_slice(&entry.size.to_le_bytes()); // compressed
            buf.extend_from_slice(&entry.size.to_le_bytes()); // uncompressed
            let name_bytes = entry.name.as_bytes();
            buf.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
            buf.extend_from_slice(&0u16.to_le_bytes()); // extra length
            buf.extend_from_slice(&0u16.to_le_bytes()); // comment length
            buf.extend_from_slice(&0u16.to_le_bytes()); // disk number start
            buf.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
            buf.extend_from_slice(&0u32.to_le_bytes()); // external attrs
            buf.extend_from_slice(&entry.local_offset.to_le_bytes());
            buf.extend_from_slice(name_bytes);
        }
        let central_size = (buf.len() as u32) - central_offset;
        // EOCD.
        buf.extend_from_slice(&0x06054b50u32.to_le_bytes());
        buf.extend_from_slice(&0u16.to_le_bytes()); // disk number
        buf.extend_from_slice(&0u16.to_le_bytes()); // disk with central dir
        buf.extend_from_slice(&(self.entries.len() as u16).to_le_bytes());
        buf.extend_from_slice(&(self.entries.len() as u16).to_le_bytes());
        buf.extend_from_slice(&central_size.to_le_bytes());
        buf.extend_from_slice(&central_offset.to_le_bytes());
        buf.extend_from_slice(&0u16.to_le_bytes()); // comment length
        buf
    }
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFFFFFF;
    for &b in data {
        let mut c = crc ^ (b as u32);
        for _ in 0..8 {
            if c & 1 == 1 {
                c = (c >> 1) ^ 0xEDB88320;
            } else {
                c >>= 1;
            }
        }
        crc = c;
    }
    crc ^ 0xFFFFFFFF
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_known_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF43926);
    }

    fn read_u32_le(buf: &[u8], off: usize) -> u32 {
        u32::from_le_bytes(buf[off..off + 4].try_into().unwrap())
    }
    fn read_u16_le(buf: &[u8], off: usize) -> u16 {
        u16::from_le_bytes(buf[off..off + 2].try_into().unwrap())
    }

    #[test]
    fn a_zip_has_local_header_central_directory_and_eocd() {
        let mut z = ZipWriter::new();
        z.add("a.txt", b"hello");
        z.add("b.txt", b"world!");
        let archive = z.finish();

        // First local header signature.
        assert_eq!(read_u32_le(&archive, 0), 0x04034b50);

        // Collect local header offsets by scanning central directory.
        // Find central directory signature.
        let mut cd_pos = None;
        for i in 0..archive.len().saturating_sub(3) {
            if read_u32_le(&archive, i) == 0x02014b50 {
                cd_pos = Some(i);
                break;
            }
        }
        let cd_pos = cd_pos.expect("central directory present");

        // EOCD at the end.
        let eocd_pos = archive.len() - 22;
        assert_eq!(read_u32_le(&archive, eocd_pos), 0x06054b50);
        assert_eq!(read_u16_le(&archive, eocd_pos + 8), 2); // entries this disk
        assert_eq!(read_u16_le(&archive, eocd_pos + 10), 2); // total entries

        let central_size = read_u32_le(&archive, eocd_pos + 12) as usize;
        let central_offset = read_u32_le(&archive, eocd_pos + 16) as usize;
        assert_eq!(central_offset, cd_pos);
        assert_eq!(central_size, archive.len() - 22 - cd_pos);

        // Parse central entries: names in order, offsets point at local headers.
        let mut pos = cd_pos;
        let mut names = Vec::new();
        let mut offsets = Vec::new();
        for _ in 0..2 {
            assert_eq!(read_u32_le(&archive, pos), 0x02014b50);
            let name_len = read_u16_le(&archive, pos + 28) as usize;
            let off = read_u32_le(&archive, pos + 42) as usize;
            let name = std::str::from_utf8(&archive[pos + 46..pos + 46 + name_len]).unwrap();
            names.push(name.to_string());
            offsets.push(off);
            // central entry fixed size 46 + name_len
            pos += 46 + name_len;
        }
        assert_eq!(names, vec!["a.txt".to_string(), "b.txt".to_string()]);
        for off in &offsets {
            assert_eq!(read_u32_le(&archive, *off), 0x04034b50);
        }
        // offsets must be the actual local header positions (first entry at 0).
        assert_eq!(offsets[0], 0);
    }

    #[test]
    fn zip_entries_are_stored_verbatim() {
        let payload_a = b"the quick brown fox";
        let payload_b = vec![0u8, 1, 2, 255, 10, 13];
        let mut z = ZipWriter::new();
        z.add("a.bin", payload_a);
        z.add("b.bin", &payload_b);
        let archive = z.finish();
        // payload bytes appear contiguously and unchanged.
        assert!(archive.windows(payload_a.len()).any(|w| w == payload_a));
        assert!(archive.windows(payload_b.len()).any(|w| w == payload_b));
    }
}
