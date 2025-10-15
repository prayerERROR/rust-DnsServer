use anyhow::{bail, Result};
use std::net::{SocketAddr, UdpSocket};
use std::env;
use std::str::FromStr;

mod header;
mod question;

use question::{Question, Answer};

fn main() -> Result<()> {
    let udp_socket = UdpSocket::bind("127.0.0.1:2053")?;
    let args: Vec<String> = env::args().collect();
    let mut buf = [0; 512];
    
    loop {
        match udp_socket.recv_from(&mut buf) {
            Ok((size, source)) => {
                println!("Received {} bytes from {}", size, source);

                // Parse request
                let h = header::parse_header(&buf[..12]);
                let qs: Vec<Question> = question::parse_questions(&buf, size);
                let mut ans: Vec<Answer> = Vec::new();

                // Check if need forward request
                if args.len() == 3 && args[1] == "--resolver" {
                    let forward_addr = SocketAddr::from_str(&args[2])?;
                    for q in qs.iter() {
                        let q_header = header::create_forward_header(&h);
                        let q_question = question::create_forward_question(q);

                        // Forward query
                        let mut query: Vec<u8> = Vec::new();
                        query.extend(q_header);
                        query.extend(q_question);
                        udp_socket.send_to(&query, forward_addr)?;

                        // Receive reponse
                        match udp_socket.recv_from(&mut buf) {
                            Ok((size, _source)) => {
                                let ttl = u32::from_be_bytes(buf[(size-10)..(size-6)].try_into()?);
                                let length = u16::from_be_bytes([buf[size-6], buf[size-5]]);
                                let data: [u8; 4] = buf[(size-4)..size].try_into()?;
                                let an = Answer{ttl, length, data};
                                ans.push(an);
                            },
                            Err(e) => {
                                bail!("Error receiving data from forward server: {}", e)
                            },
                        }
                    }
                } else {
                    for _ in 0..qs.len() {
                        let default_an = Answer{ ttl: 60, length: 4, data: [8, 8, 8, 8] };
                        ans.push(default_an);
                    }
                }

                let r_header = header::create_response_header(&h, qs.len() as u16, ans.len() as u16);
                let r_questions = question::create_response_questions(&qs);
                let r_answers = question::create_response_answers(&qs, &ans);

                let mut response: Vec<u8> = Vec::new();
                response.extend(r_header);
                response.extend(r_questions);
                response.extend(r_answers);
                udp_socket.send_to(&response, source)?;
                
            }
            Err(e) => {
                eprintln!("Error receiving data: {}", e);
                break;
            }
        }
    }

    Ok(())
}
