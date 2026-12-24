//! Async client for the Catchr public API.
pub mod models;

use std::time::Duration;

/// An authenticated client. Reuse it across requests.
pub struct Catchr {
    http: reqwest::Client,
    base_url: String,
    api_key: String,
}

impl Catchr {
    pub fn new(api_key: impl Into<String>) -> Result<Self, reqwest::Error> {
        Self::with_base_url(api_key, "https://api.catchr.io/v1")
    }

    pub fn with_base_url(
        api_key: impl Into<String>,
        base_url: &str,
    ) -> Result<Self, reqwest::Error> {
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(30))
                .redirect(reqwest::redirect::Policy::none())
                .build()?,
            base_url: base_url.trim_end_matches('/').to_owned(),
            api_key: api_key.into(),
        })
    }

    async fn get<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<T, reqwest::Error> {
        self.http
            .get(format!("{}{path}", self.base_url))
            .bearer_auth(&self.api_key)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn me(&self) -> Result<models::Me, reqwest::Error> {
        self.get("/me").await
    }

    pub async fn usage(&self) -> Result<models::Usage, reqwest::Error> {
        self.get("/usage").await
    }
}
