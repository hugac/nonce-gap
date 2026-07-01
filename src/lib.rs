pub mod json;

use std::error::Error;
use std::fmt;
use std::fs;
use std::path::Path;

#[derive(Debug)]
pub struct Tx {
    pub address: String,
    pub nonce: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gap {
    pub after: u64,
    pub start: u64,
    pub end: u64,
    pub count: u64,
}

#[derive(Debug)]
pub enum TrackerError {
    Io(std::io::Error),
    Json(json::JsonError),
    MissingField(&'static str),
}

impl fmt::Display for TrackerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TrackerError::Io(err) => write!(f, "io error: {err}"),
            TrackerError::Json(err) => write!(f, "json error: {err}"),
            TrackerError::MissingField(name) => write!(f, "missing field: {name}"),
        }
    }
}

impl Error for TrackerError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            TrackerError::Io(err) => Some(err),
            TrackerError::Json(err) => Some(err),
            TrackerError::MissingField(_) => None,
        }
    }
}

impl From<std::io::Error> for TrackerError {
    fn from(value: std::io::Error) -> Self {
        TrackerError::Io(value)
    }
}

impl From<json::JsonError> for TrackerError {
    fn from(value: json::JsonError) -> Self {
        TrackerError::Json(value)
    }
}

pub fn parse_line(line: &str) -> Result<Tx, TrackerError> {
    let address = json::string_field(line, "address")?
        .ok_or(TrackerError::MissingField("address"))?;
    let nonce = json::u64_field(line, "nonce")?
        .ok_or(TrackerError::MissingField("nonce"))?;
    Ok(Tx { address, nonce })
}

pub fn collect_for_address(log: &str, address: &str) -> Result<Vec<u64>, TrackerError> {
    let mut nonces = Vec::new();
    for line in log.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let tx = parse_line(line)?;
        if tx.address.eq_ignore_ascii_case(address) {
            nonces.push(tx.nonce);
        }
    }
    nonces.sort_unstable();
    nonces.dedup();
    Ok(nonces)
}

pub fn find_gaps(nonces: &[u64]) -> Vec<Gap> {
    let mut gaps = Vec::new();
    for pair in nonces.windows(2) {
        let after = pair[0];
        let before = pair[1];
        let Some(next) = after.checked_add(1) else {
            continue;
        };
        if before <= next {
            continue;
        }
        gaps.push(Gap {
            after,
            start: next,
            end: before - 1,
            count: before - next,
        });
    }
    gaps
}

pub fn load_file(path: &Path, address: &str) -> Result<Vec<u64>, TrackerError> {
    let log = fs::read_to_string(path)?;
    collect_for_address(&log, address)
}