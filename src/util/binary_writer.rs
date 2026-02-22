use std::io::{self, ErrorKind, Seek, SeekFrom, Write};

pub struct BinaryWriter;

impl BinaryWriter {
    pub fn write_i8<W: Write>(writer: &mut W, buf: i8) -> Result<(), io::Error> {
        let buffer: [u8; 1] = buf.to_le_bytes();
        writer.write_all(&buffer)
    }

    pub fn write_u8<W: Write>(writer: &mut W, buf: u8) -> Result<(), io::Error> {
        let buffer: [u8; 1] = buf.to_le_bytes();
        writer.write_all(&buffer)
    }

    pub fn write_i16<W: Write>(writer: &mut W, buf: i16) -> Result<(), io::Error> {
        let buffer: [u8; 2] = buf.to_le_bytes();
        writer.write_all(&buffer)
    }

    pub fn write_u16<W: Write>(writer: &mut W, buf: u16) -> Result<(), io::Error> {
        let buffer: [u8; 2] = buf.to_le_bytes();
        writer.write_all(&buffer)
    }

    pub fn write_i32<W: Write>(writer: &mut W, buf: i32) -> Result<(), io::Error> {
        let buffer: [u8; 4] = buf.to_le_bytes();
        writer.write_all(&buffer)
    }

    pub fn write_u32<W: Write>(writer: &mut W, buf: u32) -> Result<(), io::Error> {
        let buffer: [u8; 4] = buf.to_le_bytes();
        writer.write_all(&buffer)
    }

    pub fn write_four_cc<W: Write>(writer: &mut W, four_cc: &str) -> Result<(), io::Error> {
        if four_cc.len() != 4 || !four_cc.is_ascii() {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "the FourCC must be exactly 4 ASCII characters",
            ));
        }

        let buf = four_cc.as_bytes();
        writer.write_all(buf)
    }

    pub fn write_fixed_length_string<W: Write>(
        writer: &mut W,
        length: usize,
        value: &str,
    ) -> Result<(), io::Error> {
        let bytes = value.as_bytes();

        if bytes.len() >= length {
            writer.write_all(&bytes[..length])
        } else {
            let mut buffer = vec![0; length];
            buffer[..bytes.len()].copy_from_slice(bytes);
            writer.write_all(&buffer)
        }
    }

    pub fn write_wave_data<W: Write>(writer: &mut W, data: &[i16]) -> Result<(), io::Error> {
        let (_, buf, _) = unsafe { data.align_to::<u8>() };

        writer.write_all(buf)
    }

    pub fn get_position<W: Seek>(writer: &mut W) -> u64 {
        writer.stream_position().unwrap()
    }

    pub fn at_position<W: Write + Seek>(
        writer: &mut W,
        position: u64,
        action: impl FnOnce(&mut W) -> Result<(), io::Error>,
    ) -> Result<(), io::Error> {
        let old_pos = writer.stream_position()?;
        writer.seek(SeekFrom::Start(position))?;
        let result = action(writer);
        writer.seek(SeekFrom::Start(old_pos))?;

        result
    }
}
