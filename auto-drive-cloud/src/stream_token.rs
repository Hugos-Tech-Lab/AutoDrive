use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{bail, Context};
use base64::{engine::general_purpose::STANDARD, Engine};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use serde::{Deserialize, Serialize};

/// How long a token can be used to open the stream. Cloudflare allows at most
/// 24 hours; short, so a token that is passed on soon stops working.
const TOKEN_LIFETIME_SECS: u64 = 60 * 60;

/// Signs the tokens that let a viewer play the lab's live stream, which
/// requires signed URLs in Cloudflare Stream.
#[derive(Clone)]
pub struct StreamSigner {
    key_id: String,
    key: EncodingKey,
    live_input_id: String,
}

/// What the player's URL takes in place of the live input's id.
#[derive(Debug, Serialize)]
pub struct StreamToken {
    pub token: String,
    /// Unix time in seconds.
    pub expires_at: u64,
}

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,
    kid: String,
    exp: u64,
}

impl StreamSigner {
    /// `None` when no signing key is configured: everything but the video
    /// works without one.
    pub fn from_env() -> anyhow::Result<Option<Self>> {
        const NAMES: [&str; 3] = [
            "CLOUDFLARE_STREAM_KEY_ID",
            "CLOUDFLARE_STREAM_KEY_PEM",
            "CLOUDFLARE_STREAM_LIVE_INPUT_ID",
        ];
        let values = NAMES.map(|name| std::env::var(name).ok().filter(|value| !value.is_empty()));

        match values {
            [Some(key_id), Some(pem), Some(live_input_id)] => {
                Self::new(key_id, &pem, live_input_id).map(Some)
            }
            [None, None, None] => Ok(None),
            _ => bail!("set all of {} or none of them", NAMES.join(", ")),
        }
    }

    /// `pem_base64` is the key's `pem` exactly as Cloudflare returns it.
    pub(crate) fn new(
        key_id: String,
        pem_base64: &str,
        live_input_id: String,
    ) -> anyhow::Result<Self> {
        let pem = STANDARD
            .decode(pem_base64.trim())
            .context("CLOUDFLARE_STREAM_KEY_PEM is not base64")?;
        let key = EncodingKey::from_rsa_pem(&pem)
            .context("CLOUDFLARE_STREAM_KEY_PEM is not an RSA private key")?;

        Ok(Self {
            key_id,
            key,
            live_input_id,
        })
    }

    pub fn sign(&self) -> anyhow::Result<StreamToken> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        let expires_at = now + TOKEN_LIFETIME_SECS;

        let mut header = Header::new(Algorithm::RS256);
        header.kid = Some(self.key_id.clone());
        let claims = Claims {
            sub: self.live_input_id.clone(),
            kid: self.key_id.clone(),
            exp: expires_at,
        };

        Ok(StreamToken {
            token: jsonwebtoken::encode(&header, &claims, &self.key)?,
            expires_at,
        })
    }
}
