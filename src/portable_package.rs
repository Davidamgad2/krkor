use std::io::{self, Read, Seek, SeekFrom};

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "Invalid portable package.")
}

fn read_u32(file: &mut impl Read) -> io::Result<u32> {
    let mut value = [0; 4];
    file.read_exact(&mut value)?;
    Ok(u32::from_le_bytes(value))
}

// The PE32+ security directory contains a file offset, unlike the other
// directories. Locate the payload without treating certificate bytes as data.
// Windows handles signature trust independently of this format check.
pub(crate) fn payload(file: &mut (impl Read + Seek)) -> io::Result<(u64, u64)> {
    let size = file.seek(SeekFrom::End(0))?;
    file.seek(SeekFrom::Start(0x3c))?;
    let pe = u64::from(read_u32(file)?);
    file.seek(SeekFrom::Start(pe))?;
    if read_u32(file)? != 0x4550 {
        return Err(invalid());
    }
    let optional = pe + 24;
    file.seek(SeekFrom::Start(optional))?;
    if read_u32(file)? & 0xffff != 0x20b {
        return Err(invalid());
    }
    file.seek(SeekFrom::Start(optional + 108))?;
    if read_u32(file)? < 5 {
        return Err(invalid());
    }
    let security = optional + 112 + 4 * 8;
    file.seek(SeekFrom::Start(security))?;
    let offset = u64::from(read_u32(file)?);
    let bytes = u64::from(read_u32(file)?);
    let end = match (offset, bytes) {
        (0, 0) => size,
        _ if offset % 8 == 0 && bytes >= 8 && offset + bytes == size => offset,
        _ => return Err(invalid()),
    };
    let footer = end.checked_sub(16).ok_or_else(invalid)?;
    file.seek(SeekFrom::Start(footer))?;
    let mut length = [0; 8];
    let mut marker = [0; 8];
    file.read_exact(&mut length)?;
    file.read_exact(&mut marker)?;
    let length = u64::from_le_bytes(length);
    let start = footer.checked_sub(length).ok_or_else(invalid)?;
    if &marker != b"KRKORTV1" || length == 0 || start < security + 8 {
        return Err(invalid());
    }
    Ok((start, length))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn package(offset: u32, size: u32) -> Vec<u8> {
        let mut data = vec![0; 512];
        data[60] = 128;
        data[128..132].copy_from_slice(b"PE\0\0");
        data[152..154].copy_from_slice(&0x20bu16.to_le_bytes());
        data[260] = 16;
        data[296..300].copy_from_slice(&offset.to_le_bytes());
        data[300..304].copy_from_slice(&size.to_le_bytes());
        data.extend_from_slice(b"test-app");
        data.extend_from_slice(&8u64.to_le_bytes());
        data.extend_from_slice(b"KRKORTV1");
        data
    }

    #[test]
    fn reads_unsigned_and_signed_layouts() {
        let mut signed = package(536, 32);
        signed.extend_from_slice(&[0x55; 16]);
        // A marker in the certificate must never override the payload.
        signed.extend_from_slice(&24u64.to_le_bytes());
        signed.extend_from_slice(b"KRKORTV1");
        for bytes in [package(0, 0), signed] {
            assert_eq!(payload(&mut Cursor::new(bytes)).unwrap(), (512, 8));
        }
    }

    #[test]
    fn rejects_malformed_directories_and_footers() {
        let mut damaged = package(0, 0);
        damaged[535] = 0;
        let mut short = package(0, 0);
        short.truncate(130);
        for data in [
            package(0, 8),
            package(536, 8),
            package(528, 0),
            damaged,
            short,
        ] {
            assert!(payload(&mut Cursor::new(data)).is_err());
        }
        for length in [0u64, 520, u64::MAX] {
            let mut data = package(0, 0);
            data[520..528].copy_from_slice(&length.to_le_bytes());
            assert!(payload(&mut Cursor::new(data)).is_err());
        }
    }
}
