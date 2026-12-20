use std::time::Duration;

use anyhow::{Context, bail};
use serde::Deserialize;
use serde_json::json;

/// The player an API key belongs to.
#[derive(Debug, Clone)]
pub struct KeyOwner {
    pub user_id: String,
    pub username: String,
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

    pub async fn verify_api_key(&self, key: &str) -> anyhow::Result<Option<KeyOwner>> {
        if !is_well_formed_api_key(key) {
            return Ok(None);
        }

        #[derive(Deserialize)]
        struct Row {
            user_id: String,
            username: Option<String>,
        }

        let rows: Vec<Row> = self
            .request(reqwest::Method::POST, "/rest/v1/rpc/verify_api_key")
            .json(&json!({ "key": key }))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        let Some(Row { user_id, username }) = rows.into_iter().next() else {
            return Ok(None);
        };

        let Some(username) = username else {
            bail!("API key owner {user_id} has no profile");
        };

        Ok(Some(KeyOwner { user_id, username }))
    }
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
