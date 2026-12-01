use std::fmt::{self, Display};
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::NameError;

macro_rules! name_type {
    ($name:ident, $check:expr, $err:path) => {
        #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(try_from = "String", into = "String")]
        pub struct $name(String);

        impl $name {
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl FromStr for $name {
            type Err = NameError;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                let check: fn(&str) -> bool = $check;
                if check(value) {
                    Ok(Self(value.to_string()))
                } else {
                    Err($err(value.to_string()))
                }
            }
        }

        impl TryFrom<String> for $name {
            type Error = NameError;

            fn try_from(value: String) -> Result<Self, Self::Error> {
                value.parse()
            }
        }

        impl From<$name> for String {
            fn from(value: $name) -> Self {
                value.0
            }
        }

        impl Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }
    };
}

name_type!(DeskName, is_desk_name, NameError::Desk);
name_type!(OperationId, is_operation_id, NameError::Operation);
name_type!(
    DestinationName,
    quay::is_destination_name,
    NameError::Destination
);
name_type!(Unit, quay::is_unit_name, NameError::Unit);

impl Unit {
    pub fn sat() -> Self {
        Self("sat".to_string())
    }

    /// `usd` is reserved for the Stable Channels alpha door.
    pub fn is_alpha_reserved(&self) -> bool {
        self.0 == quay::UNIT_USD
    }
}

fn is_desk_name(value: &str) -> bool {
    (1..=32).contains(&value.len())
        && value
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
        && !value.starts_with('-')
        && !value.ends_with('-')
}

/// Core-banking operation ids and Quay intent ids share this alphabet, so a
/// treasury intent id can stand in as the operation id of the mint call that
/// carries it out.
pub fn is_operation_id(value: &str) -> bool {
    (1..=64).contains(&value.len())
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | ':' | '-'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_validate() {
        assert!("treasury".parse::<DeskName>().is_ok());
        assert!("lightning-ops".parse::<DeskName>().is_ok());
        assert!("Treasury".parse::<DeskName>().is_err());
        assert!("-ops".parse::<DeskName>().is_err());
        assert!("op-2026-12-01-0001".parse::<OperationId>().is_ok());
        assert!("int-7".parse::<OperationId>().is_ok());
        assert!("op 1".parse::<OperationId>().is_err());
        assert!("".parse::<OperationId>().is_err());
        assert!("till-onchain".parse::<DestinationName>().is_ok());
        assert!(
            "bcrt1qw508d6qejxtdg4y5r3zarvary0c5xw7kygt080"
                .parse::<DestinationName>()
                .is_err()
        );
        assert!("sat".parse::<Unit>().is_ok());
        assert!("usd".parse::<Unit>().expect("usd").is_alpha_reserved());
        assert!("SAT".parse::<Unit>().is_err());
    }
}
