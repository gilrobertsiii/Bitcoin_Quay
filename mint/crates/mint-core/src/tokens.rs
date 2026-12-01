use sha2::{Digest, Sha256};

/// Config stores the SHA-256 of each service token, never the token.
pub fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

pub fn is_token_hash(value: &str) -> bool {
    value.len() == 64
        && value
            .chars()
            .all(|ch| ch.is_ascii_digit() || ('a'..='f').contains(&ch))
}

/// Compares two equal-length strings without an early exit.
pub fn constant_time_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Pulls the token out of an `Authorization: Bearer <token>` header value.
pub fn bearer(header: &str) -> Option<&str> {
    let (scheme, token) = header.trim().split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let token = token.trim();
    (!token.is_empty()).then_some(token)
}

/// Finds which named holder a presented token belongs to.
pub fn match_token<'a, I>(presented: &str, holders: I) -> Option<&'a str>
where
    I: IntoIterator<Item = (&'a str, &'a str)>,
{
    let presented = hash_token(presented);
    let mut found = None;
    for (name, expected_hash) in holders {
        if constant_time_eq(&presented, expected_hash) && found.is_none() {
            found = Some(name);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_match_by_hash() {
        let hash = hash_token("desk-secret");
        assert!(is_token_hash(&hash));
        let holders = [("treasury", hash.as_str()), ("ops", "00")];
        assert_eq!(match_token("desk-secret", holders), Some("treasury"));
        assert_eq!(match_token("wrong", holders), None);
        assert_eq!(bearer("Bearer abc"), Some("abc"));
        assert_eq!(bearer("basic abc"), None);
        assert_eq!(bearer("Bearer "), None);
    }
}
