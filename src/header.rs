// header.rs

#[allow(dead_code)]
pub struct Header {
    id: u16,
    qr_opcode_aa_tc_rd: u8,
    ra_z_rcode: u8,
    qdcount: u16,
    ancount: u16,
    nscount: u16,
    arcount: u16,
}

pub fn parse_header(data: &[u8]) -> Header {
    Header {
        id: u16::from_be_bytes([data[0], data[1]]),
        qr_opcode_aa_tc_rd: data[2],
        ra_z_rcode: data[3],
        qdcount: u16::from_be_bytes([data[4], data[5]]),
        ancount: u16::from_be_bytes([data[6], data[7]]),
        nscount: u16::from_be_bytes([data[8], data[9]]),
        arcount: u16::from_be_bytes([data[10], data[11]]),
    }
}

pub fn create_header(
    id: u16,
    qr_opcode_aa_tc_rd: u8,
    ra_z_rcode: u8,
    qdcount: u16,
    ancount: u16,
    nscount: u16,
    arcount: u16,
) -> Vec<u8> {
    let mut res: Vec<u8> = Vec::new();
    res.extend(id.to_be_bytes());
    res.push(qr_opcode_aa_tc_rd);
    res.push(ra_z_rcode);
    res.extend(qdcount.to_be_bytes());
    res.extend(ancount.to_be_bytes());
    res.extend(nscount.to_be_bytes());
    res.extend(arcount.to_be_bytes());
    res
}


pub fn create_response_header(h: &Header, qs_size: u16, as_size: u16) -> Vec<u8> {
    let id = h.id;
    let qr_opcode_aa_tc_rd = h.qr_opcode_aa_tc_rd | 0x80;
    let ra_z_rcode = match qr_opcode_aa_tc_rd | 0x78 {
        x if x > 0 => 0x04,
        _ => 0,
    };
    let (qdcount, ancount, nscount, arcount) =
        (qs_size, as_size, 0u16, 0u16);
    create_header(id, qr_opcode_aa_tc_rd, ra_z_rcode, qdcount, ancount, nscount, arcount)
}


pub fn create_forward_header(h: &Header) -> Vec<u8> {
    let id = h.id;
    let qr_opcode_aa_tc_rd = h.qr_opcode_aa_tc_rd;
    let ra_z_rcode = h.ra_z_rcode;
    let (qdcount, ancount, nscount, arcount) = (1u16, 0u16, 0u16, 0u16);
    create_header(id, qr_opcode_aa_tc_rd, ra_z_rcode, qdcount, ancount, nscount, arcount)
}