//! attos-dst: test configuration pinning.
//!
//! A `Config` pins the binary, device manifest, event schema and
//! simulator build for a distributed-systems test run. Validation is
//! fail-closed: empty fields and unknown characters are rejected.
//! Fingerprints are deterministic FNV-1a over canonical fields, so
//! two machines with the same config derive the same seed.
#![forbid(unsafe_code)]

/// FNV-1a 64-bit over bytes.
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// A pinned test configuration. All fields are non-empty after
/// validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Test binary under test (e.g. "attos-runtime").
    pub binary: String,
    /// Device manifest name (e.g. "qemu-virt").
    pub devices: String,
    /// Event schema version (e.g. "foundation-v1").
    pub event_schema: String,
    /// Simulator build id (e.g. "sim-0.1.0").
    pub sim_build: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError {
    /// Empty binary field.
    EmptyBinary,
    /// Empty devices field.
    EmptyDevices,
    /// Empty event_schema field.
    EmptyEventSchema,
    /// Empty sim_build field.
    EmptySimBuild,
    /// A field contains whitespace or control characters.
    BadChars,
}

fn check_field(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| !c.is_whitespace() && !c.is_control())
}

impl Config {
    /// Validate a raw config, failing closed on empty or odd fields.
    pub fn validate(self) -> Result<Self, ConfigError> {
        if !check_field(&self.binary) {
            return Err(if self.binary.is_empty() {
                ConfigError::EmptyBinary
            } else {
                ConfigError::BadChars
            });
        }
        if !check_field(&self.devices) {
            return Err(if self.devices.is_empty() {
                ConfigError::EmptyDevices
            } else {
                ConfigError::BadChars
            });
        }
        if !check_field(&self.event_schema) {
            return Err(if self.event_schema.is_empty() {
                ConfigError::EmptyEventSchema
            } else {
                ConfigError::BadChars
            });
        }
        if !check_field(&self.sim_build) {
            return Err(if self.sim_build.is_empty() {
                ConfigError::EmptySimBuild
            } else {
                ConfigError::BadChars
            });
        }
        Ok(self)
    }

    /// Deterministic fingerprint over the canonical field order.
    pub fn fingerprint(&self) -> u64 {
        let mut h = fnv1a(b"attos-dst/v1");
        for f in [&self.binary, &self.devices, &self.event_schema, &self.sim_build] {
            h = fnv1a(f.as_bytes()) ^ h.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        }
        h
    }

    /// Derive a deterministic seed from the fingerprint.
    pub fn seed(&self) -> u64 {
        self.fingerprint() ^ 0x5DEE_CE66_E91D_36F1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> Config {
        Config {
            binary: "attos-runtime".into(),
            devices: "qemu-virt".into(),
            event_schema: "foundation-v1".into(),
            sim_build: "sim-0.1.0".into(),
        }
    }

    #[test]
    fn valid_config_passes() {
        assert_eq!(cfg().validate(), Ok(cfg()));
    }

    #[test]
    fn empty_fields_fail_closed() {
        let cases: Vec<(Config, ConfigError)> = vec![
            (Config { binary: String::new(), ..cfg() }, ConfigError::EmptyBinary),
            (Config { devices: String::new(), ..cfg() }, ConfigError::EmptyDevices),
            (Config { event_schema: String::new(), ..cfg() }, ConfigError::EmptyEventSchema),
            (Config { sim_build: String::new(), ..cfg() }, ConfigError::EmptySimBuild),
        ];
        for (c, e) in cases {
            assert_eq!(c.validate(), Err(e));
        }
    }
}

#[cfg(test)]
mod tests2 {
    use super::*;

    fn cfg() -> Config {
        Config {
            binary: "attos-runtime".into(),
            devices: "qemu-virt".into(),
            event_schema: "foundation-v1".into(),
            sim_build: "sim-0.1.0".into(),
        }
    }

    #[test]
    fn whitespace_fields_rejected() {
        let c = Config { binary: "a b".into(), ..cfg() };
        assert_eq!(c.validate(), Err(ConfigError::BadChars));
    }

    #[test]
    fn fingerprint_is_deterministic() {
        assert_eq!(cfg().fingerprint(), cfg().fingerprint());
    }

    #[test]
    fn fingerprint_distinguishes_configs() {
        let other = Config { sim_build: "sim-0.2.0".into(), ..cfg() };
        assert_ne!(cfg().fingerprint(), other.fingerprint());
    }

    #[test]
    fn seed_is_stable_and_derived() {
        assert_eq!(cfg().seed(), cfg().seed());
        assert_eq!(cfg().seed(), cfg().fingerprint() ^ 0x5DEE_CE66_E91D_36F1);
    }

    #[test]
    fn fnv1a_is_stable() {
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
    }
}
