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

/// Query results are either an array of rows or the original CSV text.
#[derive(Debug, serde::Serialize)]
#[serde(untagged)]
pub enum QueryResult {
    Rows(Vec<serde_json::Map<String, serde_json::Value>>),
    Csv(String),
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
#[derive(Default, Debug, serde::Serialize)]
pub struct ListSourcesParams {
    pub platform: Option<String>,
    pub status: Option<String>,
    pub include: Option<String>,
    pub limit: Option<u32>,
    pub cursor: Option<String>,
}
#[derive(Default, Debug, serde::Serialize)]
pub struct GetSourceParams {
    pub include: Option<String>,
}
#[derive(Default, Debug, serde::Serialize)]
pub struct ListSourceAccountsParams {
    pub scope: Option<String>,
    pub search: Option<String>,
    pub limit: Option<u32>,
    pub cursor: Option<String>,
}
#[derive(Default, Debug, serde::Serialize)]
pub struct ListAccountsParams {
    pub platform: Option<String>,
    pub scope: Option<String>,
    pub search: Option<String>,
    pub limit: Option<u32>,
    pub cursor: Option<String>,
}
#[derive(Default, Debug, serde::Serialize)]
pub struct ListDestinationsParams {
    pub platform: Option<String>,
    pub limit: Option<u32>,
    pub cursor: Option<String>,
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

    pub fn analytics(&self) -> Analytics<'_> {
        Analytics(self)
    }

    pub async fn unified_query(
        &self,
        body: &models::UnifiedQuery,
    ) -> Result<QueryResult, reqwest::Error> {
        let response = self
            .http
            .post(format!("{}/unified/query", self.base_url))
            .bearer_auth(&self.api_key)
            .json(body)
            .send()
            .await?
            .error_for_status()?;
        if body.format == Some(models::unified_query::Format::Csv) {
            Ok(QueryResult::Csv(response.text().await?))
        } else {
            Ok(QueryResult::Rows(response.json().await?))
        }
    }

    pub async fn unified_fields(
        &self,
        body: &models::UnifiedFields,
    ) -> Result<models::UnifiedFieldList, reqwest::Error> {
        self.http
            .post(format!("{}/unified/fields", self.base_url))
            .bearer_auth(&self.api_key)
            .json(body)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn list_accounts(
        &self,
        params: &ListAccountsParams,
    ) -> Result<models::AccountList, reqwest::Error> {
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
            .extend(["accounts"]);
        self.http
            .execute(request)
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn get_account(
        &self,
        platform: &str,
        id: &str,
    ) -> Result<models::Account, reqwest::Error> {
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
            .extend(["accounts", platform, id]);
        self.http
            .execute(request)
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn create_ads_ad(
        &self,
        body: &models::ActionRequest,
        stage: Option<bool>,
    ) -> Result<models::ActionResponse, reqwest::Error> {
        {
            let request = self
                .http
                .post(format!("{}/actions/ads/ad/create", self.base_url))
                .bearer_auth(&self.api_key)
                .json(body);
            if let Some(stage) = stage {
                request.query(&[("stage", stage)])
            } else {
                request
            }
        }
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
    }

    pub async fn update_ads_budget(
        &self,
        body: &models::ActionRequest,
        stage: Option<bool>,
    ) -> Result<models::ActionResponse, reqwest::Error> {
        {
            let request = self
                .http
                .post(format!("{}/actions/ads/budget/update", self.base_url))
                .bearer_auth(&self.api_key)
                .json(body);
            if let Some(stage) = stage {
                request.query(&[("stage", stage)])
            } else {
                request
            }
        }
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
    }

    pub async fn create_ads_campaign(
        &self,
        body: &models::ActionRequest,
        stage: Option<bool>,
    ) -> Result<models::ActionResponse, reqwest::Error> {
        {
            let request = self
                .http
                .post(format!("{}/actions/ads/campaign/create", self.base_url))
                .bearer_auth(&self.api_key)
                .json(body);
            if let Some(stage) = stage {
                request.query(&[("stage", stage)])
            } else {
                request
            }
        }
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
    }

    pub async fn enable_ads_campaign(
        &self,
        body: &models::ActionRequest,
        stage: Option<bool>,
    ) -> Result<models::ActionResponse, reqwest::Error> {
        {
            let request = self
                .http
                .post(format!("{}/actions/ads/campaign/enable", self.base_url))
                .bearer_auth(&self.api_key)
                .json(body);
            if let Some(stage) = stage {
                request.query(&[("stage", stage)])
            } else {
                request
            }
        }
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
    }

    pub async fn get_ads_campaign(
        &self,
        body: &models::ActionRequest,
    ) -> Result<models::ActionResponse, reqwest::Error> {
        self.http
            .post(format!("{}/actions/ads/campaign/get", self.base_url))
            .bearer_auth(&self.api_key)
            .json(body)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn list_ads_campaigns(
        &self,
        body: &models::ActionRequest,
    ) -> Result<models::ActionResponse, reqwest::Error> {
        self.http
            .post(format!("{}/actions/ads/campaign/list", self.base_url))
            .bearer_auth(&self.api_key)
            .json(body)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn pause_ads_campaign(
        &self,
        body: &models::ActionRequest,
        stage: Option<bool>,
    ) -> Result<models::ActionResponse, reqwest::Error> {
        {
            let request = self
                .http
                .post(format!("{}/actions/ads/campaign/pause", self.base_url))
                .bearer_auth(&self.api_key)
                .json(body);
            if let Some(stage) = stage {
                request.query(&[("stage", stage)])
            } else {
                request
            }
        }
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
    }

    pub async fn update_ads_campaign(
        &self,
        body: &models::ActionRequest,
        stage: Option<bool>,
    ) -> Result<models::ActionResponse, reqwest::Error> {
        {
            let request = self
                .http
                .post(format!("{}/actions/ads/campaign/update", self.base_url))
                .bearer_auth(&self.api_key)
                .json(body);
            if let Some(stage) = stage {
                request.query(&[("stage", stage)])
            } else {
                request
            }
        }
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
    }

    pub async fn confirm_action(
        &self,
        body: &models::ActionStageReference,
    ) -> Result<models::ActionResponse, reqwest::Error> {
        self.http
            .post(format!("{}/actions/confirm", self.base_url))
            .bearer_auth(&self.api_key)
            .json(body)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn get_action_status(
        &self,
        body: &models::ActionStageReference,
    ) -> Result<models::ActionResponse, reqwest::Error> {
        self.http
            .post(format!("{}/actions/status", self.base_url))
            .bearer_auth(&self.api_key)
            .json(body)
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

    pub async fn list_destinations(
        &self,
        params: &ListDestinationsParams,
    ) -> Result<models::DestinationList, reqwest::Error> {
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
            .extend(["destinations"]);
        self.http
            .execute(request)
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn get_destination(&self, id: &str) -> Result<models::Destination, reqwest::Error> {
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
            .extend(["destinations", id]);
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

    pub async fn list_sources(
        &self,
        params: &ListSourcesParams,
    ) -> Result<models::SourceList, reqwest::Error> {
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
            .extend(["sources"]);
        self.http
            .execute(request)
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn get_source(
        &self,
        id: &str,
        params: &GetSourceParams,
    ) -> Result<models::Source, reqwest::Error> {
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
            .extend(["sources", id]);
        self.http
            .execute(request)
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn list_source_accounts(
        &self,
        id: &str,
        params: &ListSourceAccountsParams,
    ) -> Result<models::AccountList, reqwest::Error> {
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
            .extend(["sources", id, "accounts"]);
        self.http
            .execute(request)
            .await?
            .error_for_status()?
            .json()
            .await
    }
}

pub struct Analytics<'a>(&'a Catchr);
pub struct CustomFields<'a>(&'a Catchr);
pub struct Expressions<'a>(&'a Catchr);
pub struct Functions<'a>(&'a Catchr);

impl<'a> Analytics<'a> {
    pub fn custom_fields(&self) -> CustomFields<'a> {
        CustomFields(self.0)
    }

    pub async fn query(&self, body: &models::Query) -> Result<QueryResult, reqwest::Error> {
        let response = self
            .0
            .http
            .post(format!("{}/analytics/query", self.0.base_url))
            .bearer_auth(&self.0.api_key)
            .json(body)
            .send()
            .await?
            .error_for_status()?;
        if body.format == Some(models::query::Format::Csv) {
            Ok(QueryResult::Csv(response.text().await?))
        } else {
            Ok(QueryResult::Rows(response.json().await?))
        }
    }
}

async fn field_response(response: reqwest::Response) -> Result<serde_json::Value, reqwest::Error> {
    let response = response.error_for_status()?;
    if response.status() == reqwest::StatusCode::NO_CONTENT {
        return Ok(serde_json::Value::Null);
    }
    response.json().await
}

impl<'a> CustomFields<'a> {
    pub fn functions(&self) -> Functions<'a> {
        Functions(self.0)
    }
    pub fn expressions(&self) -> Expressions<'a> {
        Expressions(self.0)
    }
    pub async fn list(
        &self,
        params: &serde_json::Value,
    ) -> Result<serde_json::Value, reqwest::Error> {
        let mut request = self
            .0
            .http
            .get(&self.0.base_url)
            .bearer_auth(&self.0.api_key)
            .query(params)
            .build()?;
        request
            .url_mut()
            .path_segments_mut()
            .expect("HTTP base URL")
            .pop_if_empty()
            .extend(["analytics", "custom-fields"]);
        field_response(self.0.http.execute(request).await?).await
    }

    pub async fn create(
        &self,
        body: &serde_json::Value,
        idempotency_key: &str,
    ) -> Result<serde_json::Value, reqwest::Error> {
        let mut request = self
            .0
            .http
            .post(&self.0.base_url)
            .bearer_auth(&self.0.api_key)
            .json(body)
            .header("Idempotency-Key", idempotency_key)
            .build()?;
        request
            .url_mut()
            .path_segments_mut()
            .expect("HTTP base URL")
            .pop_if_empty()
            .extend(["analytics", "custom-fields"]);
        field_response(self.0.http.execute(request).await?).await
    }

    pub async fn get(&self, id: &str) -> Result<serde_json::Value, reqwest::Error> {
        let mut request = self
            .0
            .http
            .get(&self.0.base_url)
            .bearer_auth(&self.0.api_key)
            .build()?;
        request
            .url_mut()
            .path_segments_mut()
            .expect("HTTP base URL")
            .pop_if_empty()
            .extend(["analytics", "custom-fields", id]);
        field_response(self.0.http.execute(request).await?).await
    }

    pub async fn update(
        &self,
        id: &str,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, reqwest::Error> {
        let mut request = self
            .0
            .http
            .put(&self.0.base_url)
            .bearer_auth(&self.0.api_key)
            .json(body)
            .build()?;
        request
            .url_mut()
            .path_segments_mut()
            .expect("HTTP base URL")
            .pop_if_empty()
            .extend(["analytics", "custom-fields", id]);
        field_response(self.0.http.execute(request).await?).await
    }

    pub async fn delete(
        &self,
        id: &str,
        if_match: &str,
    ) -> Result<serde_json::Value, reqwest::Error> {
        let mut request = self
            .0
            .http
            .delete(&self.0.base_url)
            .bearer_auth(&self.0.api_key)
            .header("If-Match", if_match)
            .build()?;
        request
            .url_mut()
            .path_segments_mut()
            .expect("HTTP base URL")
            .pop_if_empty()
            .extend(["analytics", "custom-fields", id]);
        field_response(self.0.http.execute(request).await?).await
    }

    pub async fn archive(
        &self,
        id: &str,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, reqwest::Error> {
        let mut request = self
            .0
            .http
            .post(&self.0.base_url)
            .bearer_auth(&self.0.api_key)
            .json(body)
            .build()?;
        request
            .url_mut()
            .path_segments_mut()
            .expect("HTTP base URL")
            .pop_if_empty()
            .extend(["analytics", "custom-fields", id, "archive"]);
        field_response(self.0.http.execute(request).await?).await
    }

    pub async fn dependencies(&self, id: &str) -> Result<serde_json::Value, reqwest::Error> {
        let mut request = self
            .0
            .http
            .get(&self.0.base_url)
            .bearer_auth(&self.0.api_key)
            .build()?;
        request
            .url_mut()
            .path_segments_mut()
            .expect("HTTP base URL")
            .pop_if_empty()
            .extend(["analytics", "custom-fields", id, "dependencies"]);
        field_response(self.0.http.execute(request).await?).await
    }

    pub async fn unarchive(
        &self,
        id: &str,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, reqwest::Error> {
        let mut request = self
            .0
            .http
            .post(&self.0.base_url)
            .bearer_auth(&self.0.api_key)
            .json(body)
            .build()?;
        request
            .url_mut()
            .path_segments_mut()
            .expect("HTTP base URL")
            .pop_if_empty()
            .extend(["analytics", "custom-fields", id, "unarchive"]);
        field_response(self.0.http.execute(request).await?).await
    }
}
impl Expressions<'_> {
    pub async fn format(
        &self,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, reqwest::Error> {
        let mut request = self
            .0
            .http
            .post(&self.0.base_url)
            .bearer_auth(&self.0.api_key)
            .json(body)
            .build()?;
        request
            .url_mut()
            .path_segments_mut()
            .expect("HTTP base URL")
            .pop_if_empty()
            .extend(["analytics", "custom-fields", "expressions", "format"]);
        field_response(self.0.http.execute(request).await?).await
    }

    pub async fn parse(
        &self,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, reqwest::Error> {
        let mut request = self
            .0
            .http
            .post(&self.0.base_url)
            .bearer_auth(&self.0.api_key)
            .json(body)
            .build()?;
        request
            .url_mut()
            .path_segments_mut()
            .expect("HTTP base URL")
            .pop_if_empty()
            .extend(["analytics", "custom-fields", "expressions", "parse"]);
        field_response(self.0.http.execute(request).await?).await
    }

    pub async fn preview(
        &self,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, reqwest::Error> {
        let mut request = self
            .0
            .http
            .post(&self.0.base_url)
            .bearer_auth(&self.0.api_key)
            .json(body)
            .build()?;
        request
            .url_mut()
            .path_segments_mut()
            .expect("HTTP base URL")
            .pop_if_empty()
            .extend(["analytics", "custom-fields", "expressions", "preview"]);
        field_response(self.0.http.execute(request).await?).await
    }

    pub async fn validate(
        &self,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, reqwest::Error> {
        let mut request = self
            .0
            .http
            .post(&self.0.base_url)
            .bearer_auth(&self.0.api_key)
            .json(body)
            .build()?;
        request
            .url_mut()
            .path_segments_mut()
            .expect("HTTP base URL")
            .pop_if_empty()
            .extend(["analytics", "custom-fields", "expressions", "validate"]);
        field_response(self.0.http.execute(request).await?).await
    }
}
impl Functions<'_> {
    pub async fn list(&self) -> Result<serde_json::Value, reqwest::Error> {
        let mut request = self
            .0
            .http
            .get(&self.0.base_url)
            .bearer_auth(&self.0.api_key)
            .build()?;
        request
            .url_mut()
            .path_segments_mut()
            .expect("HTTP base URL")
            .pop_if_empty()
            .extend(["analytics", "custom-fields", "functions"]);
        field_response(self.0.http.execute(request).await?).await
    }
}
