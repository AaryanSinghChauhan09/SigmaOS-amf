#![forbid(unsafe_code)]
//! SigmaOS-amf: AMD Advanced Media Framework model.
//!
//! Real implementation: encoders, streams, validation.
//! Replaces the 31-line stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Encoder {
    pub id: String,
    pub name: String,
    pub codec: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stream {
    pub id: String,
    pub encoder_id: String,
    pub bitrate: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AmfError {
    EmptyEncoderName,
    DuplicateEncoder(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for AmfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyEncoderName => write!(f, "encoder name must not be empty"),
            Self::DuplicateEncoder(id) => write!(f, "duplicate encoder {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for AmfError {}

pub struct Amf {
    pub name: String,
    encoders: BTreeMap<String, Encoder>,
    streams: BTreeMap<String, Stream>,
}

impl Amf {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            encoders: BTreeMap::new(),
            streams: BTreeMap::new(),
        }
    }

    pub fn add_encoder(&mut self, e: Encoder) -> Result<(), AmfError> {
        if e.name.trim().is_empty() {
            return Err(AmfError::EmptyEncoderName);
        }
        let id = e.id.clone();
        if self.encoders.contains_key(&id) {
            return Err(AmfError::DuplicateEncoder(id.clone()));
        }
        self.encoders.insert(id, e);
        Ok(())
    }

    pub fn encoder_count(&self) -> usize {
        self.encoders.len()
    }

    pub fn get_encoder(&self, id: &str) -> Option<&Encoder> {
        self.encoders.get(id)
    }

    pub fn add_stream(&mut self, s: Stream) {
        self.streams.insert(s.id.clone(), s);
    }

    pub fn get_stream(&self, id: &str) -> Option<&Stream> {
        self.streams.get(id)
    }
    /// Iterate all encoder entries in id-sorted order.
    pub fn encoder_items(&self) -> impl Iterator<Item = &Encoder> {
        self.encoders.values()
    }
    /// Iterate all stream entries in id-sorted order.
    pub fn stream_items(&self) -> impl Iterator<Item = &Stream> {
        self.streams.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.encoders.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [flat(&e.id), flat(&e.name), flat(&e.codec)].join("\t")
            ));
        }
        for e in self.streams.values() {
            out.push_str(&format!(
                "T1\t{}\n",
                [flat(&e.id), flat(&e.encoder_id), flat(&e.bitrate)].join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, AmfError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(AmfError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || AmfError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_encoder(Encoder {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        codec: v[2].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                ["T1", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_stream(Stream {
                        id: v[0].to_string(),
                        encoder_id: v[1].to_string(),
                        bitrate: v[2].to_string(),
                    });
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_aaa() {
        let a = Amf::new("Amf");
        assert_eq!(a.name, "Amf");
        assert_eq!(a.encoder_count(), 0);
    }

    #[test]
    fn test_add_aaa() {
        let mut a = Amf::new("Amf");
        let encoder = Encoder {
            id: "e1".into(),
            name: "h264".into(),
            codec: "AVC".into(),
        };
        a.add_encoder(encoder).unwrap();
        assert_eq!(a.encoder_count(), 1);
    }

    #[test]
    fn test_empty_rejected_aaa() {
        let mut a = Amf::new("Amf");
        let encoder = Encoder {
            id: "x".into(),
            name: "".into(),
            codec: "x".into(),
        };
        assert!(a.add_encoder(encoder).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut a = Amf::new("Amf");
        let encoder = Encoder {
            id: "x".into(),
            name: "X".into(),
            codec: "x".into(),
        };
        a.add_encoder(encoder).unwrap();
        let encoder2 = Encoder {
            id: "x".into(),
            name: "X".into(),
            codec: "x".into(),
        };
        assert!(a.add_encoder(encoder2).is_err());
    }
}
