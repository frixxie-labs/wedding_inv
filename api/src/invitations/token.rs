use std::fmt;

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};

const TOKEN_BYTES: usize = 32;
const TOKEN_CHARS: usize = 43;

/// A private invitation token. Only shown once, when issued; the database
/// stores its digest. `Debug` and `Display` are redacted so tokens never
/// end up in logs by accident.
#[derive(Clone, PartialEq, Eq)]
pub struct Token([u8; TOKEN_BYTES]);

/// SHA-256 digest of a token, as stored in `invitation_group.token_digest`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct TokenDigest(pub [u8; 32]);

impl Token {
    #[must_use]
    pub fn generate() -> Self {
        let mut bytes = [0u8; TOKEN_BYTES];
        rand::fill(&mut bytes);
        Self(bytes)
    }

    /// Parses the URL form. Anything that is not exactly a 43-character
    /// URL-safe base64 encoding of 32 bytes is rejected.
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        if s.len() != TOKEN_CHARS {
            return None;
        }
        let bytes = URL_SAFE_NO_PAD.decode(s).ok()?;
        bytes.try_into().ok().map(Self)
    }

    #[must_use]
    pub fn encode(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.0)
    }

    #[must_use]
    pub fn digest(&self) -> TokenDigest {
        TokenDigest(Sha256::digest(self.0).into())
    }

    #[must_use]
    pub fn link(&self, base_url: &str) -> String {
        format!("{}/i/{}", base_url.trim_end_matches('/'), self.encode())
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn any_token() -> impl Strategy<Value = Token> {
        any::<[u8; 32]>().prop_map(Token)
    }

    proptest! {
        #[test]
        fn encoding_round_trips(token in any_token()) {
            prop_assert_eq!(Token::parse(&token.encode()), Some(token));
        }

        #[test]
        fn encoded_tokens_are_url_safe_and_fixed_length(token in any_token()) {
            let encoded = token.encode();
            prop_assert_eq!(encoded.len(), TOKEN_CHARS);
            prop_assert!(encoded.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
        }

        #[test]
        fn digest_is_deterministic_and_distinguishes_tokens(a in any_token(), b in any_token()) {
            prop_assert!(a.digest() == a.clone().digest());
            prop_assert_eq!(a == b, a.digest() == b.digest());
        }

        #[test]
        fn parse_rejects_anything_but_valid_tokens(s in "\\PC{0,60}") {
            if let Some(token) = Token::parse(&s) {
                prop_assert_eq!(token.encode(), s);
            }
        }
    }

    #[test]
    fn generated_tokens_are_unique() {
        let tokens: std::collections::HashSet<_> =
            (0..1000).map(|_| Token::generate().encode()).collect();
        assert_eq!(tokens.len(), 1000);
    }

    #[test]
    fn debug_output_never_contains_the_token() {
        let token = Token::generate();
        assert!(!format!("{token:?}").contains(&token.encode()));
    }

    #[test]
    fn link_joins_base_url_and_token() {
        let token = Token::generate();
        assert_eq!(
            token.link("https://example.test/"),
            format!("https://example.test/i/{}", token.encode())
        );
    }
}
