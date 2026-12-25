//! Async client for the Catchr public API.
pub mod models;
/// Values accepted by connector field discovery.
#[derive(Debug, serde::Deserialize)]
#[serde(untagged)]
pub enum SourceOption {
    Text(String),
    Flag(bool),
    Integer(i64),
    Number(f64),
    Multiple(Vec<String>),
}

pub type SourceOptions = std::collections::BTreeMap<String, SourceOption>;

fn option_pairs(options: &SourceOptions) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    for (name, value) in options {
        let key = format!("options[{name}]");
        match value {
            SourceOption::Text(text) => pairs.push((key, text.clone())),
            SourceOption::Integer(value) => pairs.push((key, value.to_string())),
            SourceOption::Number(value) => pairs.push((key, value.to_string())),
            SourceOption::Flag(flag) => pairs.push((key, flag.to_string())),
            SourceOption::Multiple(values) => {
                for (i, item) in values.iter().enumerate() {
                    pairs.push((format!("{key}[{i}]"), item.clone()));
                }
            }
        }
    }
    pairs
}

#[derive(Default, Debug, serde::Serialize)]
pub struct ListConnectorsParams {
    pub category: Option<String>,
    pub capability: Option<String>,
}
#[derive(Default, Debug, serde::Serialize)]
pub struct ListConnectorFieldsParams {
    pub kind: Option<String>,
    pub search: Option<String>,
    pub group: Option<String>,
    pub origin: Option<String>,
    pub limit: Option<u32>,
    pub cursor: Option<String>,
    pub source_id: Option<String>,
    pub account_id: Option<String>,
    #[serde(skip)]
    pub options: SourceOptions,
}
#[derive(Default, Debug, serde::Serialize)]
pub struct GetConnectorFieldParams {
    pub source_id: Option<String>,
    pub account_id: Option<String>,
    #[serde(skip)]
    pub options: SourceOptions,
}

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

    pub async fn list_connectors(
        &self,
        params: &ListConnectorsParams,
    ) -> Result<models::ConnectorList, reqwest::Error> {
        let mut request = self
            .http
            .get(&self.base_url)
            .bearer_auth(&self.api_key)
            .query(params)
            .build()?;
        request
            .url_mut()
            .path_segments_mut()
            .expect("HTTP base URL")
            .pop_if_empty()
            .extend(["connectors"]);
        self.http
            .execute(request)
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn get_connector(&self, platform: &str) -> Result<models::Connector, reqwest::Error> {
        let mut request = self
            .http
            .get(&self.base_url)
            .bearer_auth(&self.api_key)
            .build()?;
        request
            .url_mut()
            .path_segments_mut()
            .expect("HTTP base URL")
            .pop_if_empty()
            .extend(["connectors", platform]);
        self.http
            .execute(request)
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn list_connector_actions(
        &self,
        platform: &str,
    ) -> Result<models::ConnectorActions, reqwest::Error> {
        let mut request = self
            .http
            .get(&self.base_url)
            .bearer_auth(&self.api_key)
            .build()?;
        request
            .url_mut()
            .path_segments_mut()
            .expect("HTTP base URL")
            .pop_if_empty()
            .extend(["connectors", platform, "actions"]);
        self.http
            .execute(request)
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn get_connector_action(
        &self,
        platform: &str,
        id: &str,
    ) -> Result<models::ConnectorAction, reqwest::Error> {
        let mut request = self
            .http
            .get(&self.base_url)
            .bearer_auth(&self.api_key)
            .build()?;
        request
            .url_mut()
            .path_segments_mut()
            .expect("HTTP base URL")
            .pop_if_empty()
            .extend(["connectors", platform, "actions", id]);
        self.http
            .execute(request)
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn get_connector_destination(
        &self,
        platform: &str,
    ) -> Result<models::ConnectorDestination, reqwest::Error> {
        let mut request = self
            .http
            .get(&self.base_url)
            .bearer_auth(&self.api_key)
            .build()?;
        request
            .url_mut()
            .path_segments_mut()
            .expect("HTTP base URL")
            .pop_if_empty()
            .extend(["connectors", platform, "destination"]);
        self.http
            .execute(request)
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn list_connector_fields(
        &self,
        platform: &str,
        params: &ListConnectorFieldsParams,
    ) -> Result<models::ConnectorFields, reqwest::Error> {
        let mut request = self
            .http
            .get(&self.base_url)
            .bearer_auth(&self.api_key)
            .query(&option_pairs(&params.options))
            .query(params)
            .build()?;
        request
            .url_mut()
            .path_segments_mut()
            .expect("HTTP base URL")
            .pop_if_empty()
            .extend(["connectors", platform, "source", "fields"]);
        self.http
            .execute(request)
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn get_connector_field(
        &self,
        platform: &str,
        id: &str,
        params: &GetConnectorFieldParams,
    ) -> Result<models::ConnectorFieldDetail, reqwest::Error> {
        let mut request = self
            .http
            .get(&self.base_url)
            .bearer_auth(&self.api_key)
            .query(&option_pairs(&params.options))
            .query(params)
            .build()?;
        request
            .url_mut()
            .path_segments_mut()
            .expect("HTTP base URL")
            .pop_if_empty()
            .extend(["connectors", platform, "source", "fields", id]);
        self.http
            .execute(request)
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
