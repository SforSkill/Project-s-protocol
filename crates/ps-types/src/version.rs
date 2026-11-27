//! Wire compatibility between client, server and replay readers.

use serde::{Deserialize, Serialize};
use std::fmt;

/// `major` changes break the wire format; `minor` only adds optional data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ProtocolVersion {
    pub major: u16,
    pub minor: u16,
}

/// Version of the game messages exchanged between client and server.
pub const PROTOCOL_VERSION: ProtocolVersion = ProtocolVersion { major: 1, minor: 0 };

impl ProtocolVersion {
    pub const fn new(major: u16, minor: u16) -> Self {
        Self { major, minor }
    }

    /// A peer speaking `other` can talk to us when the major versions match.
    pub fn is_compatible_with(self, other: ProtocolVersion) -> bool {
        self.major == other.major
    }
}

impl fmt::Display for ProtocolVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn major_decides_compatibility() {
        let v = ProtocolVersion::new(1, 0);
        assert!(v.is_compatible_with(ProtocolVersion::new(1, 7)));
        assert!(!v.is_compatible_with(ProtocolVersion::new(2, 0)));
        assert_eq!(v.to_string(), "1.0");
    }
}
