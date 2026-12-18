use crc::{CRC_32_ISO_HDLC, Crc};

const CRC32: Crc<u32> = Crc::<u32>::new(&CRC_32_ISO_HDLC);

pub const PACKET_SIZE: usize = 256;
pub const HEADER_SIZE: usize = 4;
pub const CRC_SIZE: usize = 4;
pub const DATA_SIZE: usize = PACKET_SIZE - HEADER_SIZE - CRC_SIZE;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpiPacket {
    pub packet_number: u8,
    pub total_packets: u8,
    pub data_length: u8,
    pub data: [u8; DATA_SIZE],
    pub crc: u32,
}

#[derive(Debug)]
pub enum SpiPacketError {
    InvalidSize,
    InvalidLength,
    InvalidPacketNumber,
    InvalidTotalPackets,
    TooManyPackets,
    CrcMismatch,
}

impl SpiPacket {
    pub fn new(packet_number: u8, total_packets: u8, data: &[u8]) -> Result<Self, SpiPacketError> {
        if data.len() > DATA_SIZE || data.len() > u8::MAX as usize {
            return Err(SpiPacketError::InvalidLength);
        }

        let mut packet = Self {
            packet_number,
            total_packets,
            data_length: data.len() as u8,
            data: [0u8; DATA_SIZE],
            crc: 0,
        };

        packet.data[..data.len()].copy_from_slice(data);
        packet.crc = packet.calculate_crc();

        Ok(packet)
    }

    fn calculate_crc(&self) -> u32 {
        let mut digest = CRC32.digest();

        digest.update(&[self.packet_number]);
        digest.update(&[self.total_packets]);
        digest.update(&[self.data_length]);
        digest.update(&self.data[..self.data_length as usize]);

        digest.finalize()
    }

    pub fn to_bytes(&self) -> [u8; PACKET_SIZE] {
        let mut output = [0u8; PACKET_SIZE];

        output[0] = self.packet_number;
        output[1] = self.total_packets;
        output[2] = self.data_length;
        // output[3] is reserved and remains 0.

        output[HEADER_SIZE..HEADER_SIZE + DATA_SIZE].copy_from_slice(&self.data);

        let crc_offset = HEADER_SIZE + DATA_SIZE;
        output[crc_offset..PACKET_SIZE].copy_from_slice(&self.crc.to_le_bytes());

        output
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SpiPacketError> {
        if bytes.len() != PACKET_SIZE {
            return Err(SpiPacketError::InvalidSize);
        }

        let packet_number = bytes[0];
        let total_packets = bytes[1];
        let data_length = bytes[2];

        if total_packets == 0 {
            return Err(SpiPacketError::InvalidTotalPackets);
        }

        if packet_number >= total_packets {
            return Err(SpiPacketError::InvalidPacketNumber);
        }

        if data_length as usize > DATA_SIZE {
            return Err(SpiPacketError::InvalidLength);
        }

        let mut data = [0u8; DATA_SIZE];
        data.copy_from_slice(&bytes[HEADER_SIZE..HEADER_SIZE + DATA_SIZE]);

        let crc_offset = HEADER_SIZE + DATA_SIZE;
        let crc = u32::from_le_bytes([
            bytes[crc_offset],
            bytes[crc_offset + 1],
            bytes[crc_offset + 2],
            bytes[crc_offset + 3],
        ]);

        let packet = Self {
            packet_number,
            total_packets,
            data_length,
            data,
            crc,
        };

        if packet.calculate_crc() != crc {
            return Err(SpiPacketError::CrcMismatch);
        }

        Ok(packet)
    }

    pub fn payload(&self) -> &[u8] {
        &self.data[..self.data_length as usize]
    }

    pub fn is_last(&self) -> bool {
        self.packet_number == self.total_packets - 1
    }
}

/// Zero-allocation view over a payload slice that yields `SpiPacket` frames on the fly.
#[derive(Debug, Clone, Copy)]
pub struct SpiPackets<'a> {
    data: &'a [u8],
    total_packets: u8,
}

impl<'a> SpiPackets<'a> {
    /// Validates payload length and prepares a zero-allocation packet stream.
    pub fn from_payload(data: &'a [u8]) -> Result<Self, SpiPacketError> {
        let total_packets = data.len().div_ceil(DATA_SIZE).max(1);

        if total_packets > u8::MAX as usize {
            return Err(SpiPacketError::TooManyPackets);
        }

        Ok(Self {
            data,
            total_packets: total_packets as u8,
        })
    }

    pub fn len(&self) -> usize {
        self.total_packets as usize
    }

    pub fn is_empty(&self) -> bool {
        false
    }

    /// Yields each 256-byte `SpiPacket` on the stack without allocating a `Vec<SpiPacket>`.
    pub fn iter(&self) -> SpiPacketIter<'a> {
        SpiPacketIter {
            data: self.data,
            total_packets: self.total_packets,
            current_index: 0,
        }
    }
}

pub struct SpiPacketIter<'a> {
    data: &'a [u8],
    total_packets: u8,
    current_index: u8,
}

impl<'a> Iterator for SpiPacketIter<'a> {
    type Item = SpiPacket;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current_index >= self.total_packets {
            return None;
        }

        let index = self.current_index;
        self.current_index += 1;

        let start = index as usize * DATA_SIZE;
        let end = (start + DATA_SIZE).min(self.data.len());
        let chunk = if start < self.data.len() {
            &self.data[start..end]
        } else {
            &[]
        };

        // Bounds and length were already validated in `SpiPackets::from_payload`
        Some(SpiPacket::new(index, self.total_packets, chunk).expect("validated packet chunk"))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = (self.total_packets - self.current_index) as usize;
        (remaining, Some(remaining))
    }
}

impl<'a> ExactSizeIterator for SpiPacketIter<'a> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_packet_serialization_round_trip() {
        let payload: Vec<u8> = (0..1000).map(|i| (i % 256) as u8).collect();
        let packets = SpiPackets::from_payload(&payload).unwrap();

        let mut wire_bytes = Vec::new();
        for packet in packets.iter() {
            wire_bytes.extend_from_slice(&packet.to_bytes());
        }

        let mut reassembled = Vec::new();
        for frame in wire_bytes.chunks_exact(PACKET_SIZE) {
            let decoded_packet = SpiPacket::from_bytes(frame).unwrap();
            reassembled.extend_from_slice(decoded_packet.payload());
        }

        assert_eq!(reassembled, payload);
    }

    #[test]
    fn test_empty_payload_produces_single_packet() {
        let packets = SpiPackets::from_payload(&[]).unwrap();
        let items: Vec<SpiPacket> = packets.iter().collect();

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].packet_number, 0);
        assert_eq!(items[0].total_packets, 1);
        assert_eq!(items[0].data_length, 0);
        assert!(items[0].is_last());
    }
}
