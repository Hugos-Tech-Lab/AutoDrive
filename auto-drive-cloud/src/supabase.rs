use std::time::Duration;

use anyhow::{Context, bail};
use serde::Deserialize;
use serde_json::json;

/// Account type, from `profiles.role`. Lab workers can act on anyone's runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Player,
    LabWorker,
}

/// A player's public profile.
#[derive(Debug, Clone, Deserialize)]
pub struct Profile {
    pub username: String,
    pub role: Role,
}

#[derive(Debug, Clone)]
pub struct Supabase {
    client: reqwest::Client,
    url: String,
    service_key: String,
}

impl Supabase {
    pub fn from_env() -> anyhow::Result<Self> {
        let url = std::env::var("SUPABASE_URL").context("SUPABASE_URL is not set")?;
        let service_key = std::env::var("SUPABASE_SERVICE_ROLE_KEY")
            .context("SUPABASE_SERVICE_ROLE_KEY is not set")?;

        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()?;

        Ok(Self {
            client,
            url: url.trim_end_matches('/').to_string(),
            service_key,
        })
    }

    #[cfg(test)]
    pub fn at(url: String) -> Self {
        Self {
            client: reqwest::Client::new(),
            url,
            service_key: "test".into(),
        }
    }

    fn request(&self, method: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        let request = self
            .client
            .request(method, format!("{}{}", self.url, path))
            .header("apikey", &self.service_key);

        if self.service_key.starts_with("eyJ") {
            request.bearer_auth(&self.service_key)
        } else {
            request
        }
    }

    /// The user id an API key belongs to, or `None` for an unknown key.
    pub async fn verify_api_key(&self, key: &str) -> anyhow::Result<Option<String>> {
        if !is_well_formed_api_key(key) {
            return Ok(None);
        }

        #[derive(Deserialize)]
        struct Row {
            user_id: String,
        }

        let rows: Vec<Row> = self
            .request(reqwest::Method::POST, "/rest/v1/rpc/verify_api_key")
            .json(&json!({ "key": key }))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        Ok(rows.into_iter().next().map(|row| row.user_id))
    }

    /// The user id a signed-in session's access token belongs to, or `None`
    /// when the token is invalid, expired, or its session was signed out.
    ///
    /// Asks Supabase Auth rather than checking the signature here, so a
    /// sign-out or a deleted account takes effect at once.
    pub async fn verify_access_token(&self, token: &str) -> anyhow::Result<Option<String>> {
        if !looks_like_jwt(token) {
            return Ok(None);
        }

        #[derive(Deserialize)]
        struct User {
            id: String,
        }

        let response = self
            .client
            .get(format!("{}/auth/v1/user", self.url))
            .header("apikey", &self.service_key)
            .bearer_auth(token)
            .send()
            .await?;

        // 401/403 (and 4xx in general) mean the token was refused; anything
        // else unexpected means Supabase could not answer.
        if response.status().is_client_error() {
            return Ok(None);
        }

        let user: User = response.error_for_status()?.json().await?;
        Ok(Some(user.id))
    }

    pub async fn profile(&self, user_id: &str) -> anyhow::Result<Profile> {
        // A uuid from Supabase; checked so it cannot change the query.
        if user_id.is_empty() || !user_id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') {
            bail!("unexpected user id ({user_id})");
        }

        let rows: Vec<Profile> = self
            .request(
                reqwest::Method::GET,
                &format!("/rest/v1/profiles?id=eq.{user_id}&select=username,role"),
            )
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        match rows.into_iter().next() {
            Some(profile) => Ok(profile),
            None => bail!("user {user_id} has no profile"),
        }
    }
}

/// Three non-empty base64url sections separated by dots.
fn looks_like_jwt(token: &str) -> bool {
    let parts: Vec<&str> = token.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        })
}

/// `adk_` followed by 64 lowercase hex characters.
fn is_well_formed_api_key(key: &str) -> bool {
    key.strip_prefix("adk_").is_some_and(|hex| {
        hex.len() == 64 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    })
}

#[cfg(test)]
mod tests {
    use super::is_well_formed_api_key;

    #[test]
    fn api_key_format() {
        assert!(is_well_formed_api_key(&format!("adk_{}", "0a".repeat(32))));
        assert!(!is_well_formed_api_key(&format!("adk_{}", "0A".repeat(32))));
        assert!(!is_well_formed_api_key(&format!("adk_{}", "0a".repeat(31))));
        assert!(!is_well_formed_api_key(&format!("adk{}", "0a".repeat(32))));
        assert!(!is_well_formed_api_key(""));
    }
}
