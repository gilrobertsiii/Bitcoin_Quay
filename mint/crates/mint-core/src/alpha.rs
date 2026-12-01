use std::fmt::{self, Display};

use thiserror::Error;

/// The three switches an alpha feature needs before it can be armed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlphaLock {
    /// The binary was built with the feature's Cargo feature.
    CompileFeature,
    /// The runtime config turns the feature on.
    RuntimeSwitch,
    /// The loaded Quay profile lists the feature in `alpha_features`.
    ProfileFeature,
}

impl Display for AlphaLock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            AlphaLock::CompileFeature => "the compile-time Cargo feature",
            AlphaLock::RuntimeSwitch => "the runtime [alpha] switch",
            AlphaLock::ProfileFeature => "the Quay profile's alpha_features entry",
        })
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum AlphaError {
    #[error("alpha feature `{feature}` was requested, but {missing} is not set")]
    MissingLock {
        feature: &'static str,
        missing: AlphaLock,
    },
    #[error("alpha feature `{0}` is armed but not active in this release")]
    NotActive(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlphaStatus {
    /// Nothing asked for the feature.
    Off,
    /// All three locks are set. The feature still does nothing until an
    /// activation release.
    Armed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlphaLocks {
    pub feature: &'static str,
    pub compiled: bool,
    pub runtime: bool,
    pub profile: bool,
}

impl AlphaLocks {
    /// Off when neither the runtime switch nor the profile asks for the
    /// feature. Once either asks, every lock must be set or startup fails
    /// with the first missing lock.
    pub fn check(&self) -> Result<AlphaStatus, AlphaError> {
        if !self.runtime && !self.profile {
            return Ok(AlphaStatus::Off);
        }
        let missing = [
            (self.compiled, AlphaLock::CompileFeature),
            (self.runtime, AlphaLock::RuntimeSwitch),
            (self.profile, AlphaLock::ProfileFeature),
        ]
        .into_iter()
        .find(|(set, _)| !set)
        .map(|(_, lock)| lock);
        match missing {
            Some(missing) => Err(AlphaError::MissingLock {
                feature: self.feature,
                missing,
            }),
            None => Ok(AlphaStatus::Armed),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn locks(compiled: bool, runtime: bool, profile: bool) -> AlphaLocks {
        AlphaLocks {
            feature: "stable-channels",
            compiled,
            runtime,
            profile,
        }
    }

    #[test]
    fn each_missing_lock_is_named() {
        assert_eq!(locks(false, false, false).check(), Ok(AlphaStatus::Off));
        assert_eq!(locks(true, false, false).check(), Ok(AlphaStatus::Off));
        assert_eq!(
            locks(false, true, true).check(),
            Err(AlphaError::MissingLock {
                feature: "stable-channels",
                missing: AlphaLock::CompileFeature
            })
        );
        assert_eq!(
            locks(true, false, true).check(),
            Err(AlphaError::MissingLock {
                feature: "stable-channels",
                missing: AlphaLock::RuntimeSwitch
            })
        );
        assert_eq!(
            locks(true, true, false).check(),
            Err(AlphaError::MissingLock {
                feature: "stable-channels",
                missing: AlphaLock::ProfileFeature
            })
        );
        assert_eq!(locks(true, true, true).check(), Ok(AlphaStatus::Armed));
    }
}
