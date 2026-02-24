use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProtocolError {
    #[error("syntax error")]
    Syntax,
}

#[derive(Debug)]
pub enum Command {
    Set { key: String, value: String, ttl_secs: Option<usize> },
    Get { key: String },
    Del { key: String },
}

pub fn parse_command(line: &str) -> Result<Command, ProtocolError> {
    let cleaned = line.trim().replace('\r', "");   // ✅ important for Windows telnet
    let parts: Vec<&str> = cleaned.split_whitespace().collect();
    if parts.is_empty() {
        return Err(ProtocolError::Syntax);
    }

    // println!("DEBUG parts = {:?}", parts);

    match parts[0].to_uppercase().as_str() {
        "SET" if parts.len() == 3 || parts.len() == 4 => {
            let key = parts[1].to_string();
            let value = parts[2].to_string();
            let ttl_secs = if parts.len() == 4 {
                Some(parts[3].parse::<usize>().map_err(|_| ProtocolError::Syntax)?)
            } else {
                None
            };
            Ok(Command::Set { key, value, ttl_secs })
        }
        "GET" if parts.len() == 2 => Ok(Command::Get { key: parts[1].to_string() }),
        "DEL" if parts.len() == 2 => Ok(Command::Del { key: parts[1].to_string() }),
        _ => Err(ProtocolError::Syntax),
    }
}