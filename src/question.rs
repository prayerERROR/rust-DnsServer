// question.rs

#[allow(dead_code)]
#[derive(Debug)]
pub struct Question {
    pub name: String,
    pub qtype: u16,
    pub qclass: u16,
}

#[allow(dead_code)]
#[derive(Debug)]
pub struct Answer {
    pub ttl: u32,
    pub length: u16,
    pub data: [u8;4],
}


pub fn parse_questions(buf: &[u8], size: usize) -> Vec<Question> {
    let mut questions: Vec<Question> = Vec::new();
    let mut idx = 12usize;
    
    while idx < size {
        let mut sub_names: Vec<String> = Vec::new();
        let mut original_idx: Option<usize> = None;
        
        while buf[idx] > 0 {
            let length = buf[idx] as usize;
            if length >= 192 {
                if original_idx.is_none() {
                    original_idx = Some(idx + 2);
                }
                idx = (u16::from_be_bytes([buf[idx], buf[idx+1]]) & 0x3fff) as usize;
            } else if 0 < length && length < 64 {
                idx += 1;
                let sub_name = String::from_utf8_lossy(&buf[idx..idx+length]);
                sub_names.push(sub_name.into_owned());
                idx += length as usize;
            } else {
                break;
            }
        }

        if sub_names.len() == 0 {
            break
        }

        idx = match original_idx {
            Some(o_idx) => o_idx,
            None => idx + 1,
        };

        let name = sub_names.join(".");
        let qtype = u16::from_be_bytes([buf[idx], buf[idx+1]]);
        let qclass = u16::from_be_bytes([buf[idx+2], buf[idx+3]]);
        idx += 4;

        questions.push( Question{name, qtype, qclass} );
    }

    questions
}


pub fn create_response_questions(qs: &Vec<Question>) -> Vec<u8> {
    let mut res: Vec<u8> = Vec::new();
    for q in qs.iter() {
        let sub_names: Vec<&str> = q.name.split('.').collect();
        for sub_name in sub_names {
            res.push(sub_name.len() as u8);
            res.extend(sub_name.as_bytes());
        }

        res.push(0);    // End of domain names
        res.extend([0, 1]); // Question type, 1 -> "A"
        res.extend([0, 1]); // Question class, 1 -> "IN"
    }

    res
}


pub fn create_response_answers(
    qs: &Vec<Question>,
    ans: &Vec<Answer>
) -> Vec<u8> {
    // Assume qs and ans have same size
    let mut res: Vec<u8> = Vec::new();
    let n = qs.len();
    
    for i in 0..n {
        let (q, an) = (&qs[i], &ans[i]);

        // Push question to message buffer 
        let sub_names: Vec<&str> = q.name.split('.').collect();
        for sub_name in sub_names {
            res.push(sub_name.len() as u8);
            res.extend(sub_name.as_bytes());
        }
        res.push(0);
        res.extend([0, 1]);
        res.extend([0, 1]);

        // Push answer to message buffer
        res.extend(an.ttl.to_be_bytes());
        res.extend(an.length.to_be_bytes());
        res.extend_from_slice(&an.data);
    }

    res
}

pub fn create_forward_question(q: &Question) -> Vec<u8> {
    let mut res: Vec<u8> = Vec::new();

    let sub_names: Vec<&str> = q.name.split('.').collect();
    for sub_name in sub_names {
        res.push(sub_name.len() as u8);
        res.extend(sub_name.as_bytes());
    }

    res.push(0);
    res.extend([0, 1]);
    res.extend([0, 1]);
    res
}