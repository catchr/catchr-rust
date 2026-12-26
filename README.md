# Catchr Rust SDK

[![Client checks](https://github.com/catchr/catchr-rust/actions/workflows/client.yml/badge.svg?branch=main)](https://github.com/catchr/catchr-rust/actions/workflows/client.yml)
[![License MIT](https://img.shields.io/badge/license-MIT-7d41f5)](LICENSE)
[![API v1](https://img.shields.io/badge/Catchr_API-v1-1c1642)](https://docs.catchr.io/api/)

Query marketing data from [Catchr](https://www.catchr.io). Discover available
fields, find active accounts and export a campaign report as JSON or CSV.

[API reference](https://docs.catchr.io/api/) · [Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

## Install from source

This is a private preview. From the repository root, use Rust 1.91.1 and Cargo.

~~~sh
cargo build --locked
~~~

Cargo package `catchr-sdk` exposes the library `catchr`. Use `use catchr::Catchr;` in Rust code.

## Verify your workspace

Store the key from **Settings → API** in the `CATCHR_API_KEY` environment
variable on your server. Keep it out of source control and browser code.
Leave `CATCHR_BASE_URL` unset for Catchr. Only override it for a trusted
test server with a separate test key.

~~~rust
use catchr::Catchr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::new(std::env::var("CATCHR_API_KEY")?)?;
    println!("{:?}", client.me().await?);
    Ok(())
}
~~~

Check the organization name and string ID before requesting any data.

## Get campaign clicks for the last seven days

[Find your active Facebook Ads account and source](https://docs.catchr.io/api/query/).
Replace `act_111` and `1` in [query.json](query.json) with those IDs.
Run the [campaign example](examples/campaigns.rs) from the repository root.

~~~sh
cargo run --locked --example campaigns
~~~

Example output

~~~json
[{"campaign_name":"Paris, France","clicks":12}]
~~~

An empty array means no rows matched. Check the date range and filters.
For HTTP 401, verify the workspace and replace stale keys. For HTTP 404,
check the requested identifier and whether the connector supports the action.

## Operation reference

Run examples separately with your own IDs. The unknown action example
demonstrates HTTP 404. Usage covers the rolling last 30 days. A null
limit means unlimited capacity. See [usage.json](usage.json).

### GET /v1/accounts – List accounts across sources grouped by platform and account ID

~~~rust
use catchr::Catchr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::new(std::env::var("CATCHR_API_KEY")?)?;
    println!("{:?}", client.list_accounts(&catchr::ListAccountsParams { scope: Some("available".into()), platform: Some("facebook-ads".into()), ..Default::default() }).await?);
    Ok(())
}
~~~

### GET /v1/accounts/{platform}/{id} – Get one account and its source activations

~~~rust
use catchr::Catchr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::new(std::env::var("CATCHR_API_KEY")?)?;
    println!("{:?}", client.get_account("facebook-ads", "act_111").await?);
    Ok(())
}
~~~

### GET /v1/connectors – List available connectors

~~~rust
use catchr::Catchr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::new(std::env::var("CATCHR_API_KEY")?)?;
    println!("{:?}", client.list_connectors(&catchr::ListConnectorsParams { category: Some("ads".into()), capability: Some("source".into()) }).await?);
    Ok(())
}
~~~

### GET /v1/connectors/{platform} – Describe the capabilities and options of a connector

~~~rust
use catchr::Catchr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::new(std::env::var("CATCHR_API_KEY")?)?;
    println!("{:?}", client.get_connector("facebook-ads").await?);
    Ok(())
}
~~~

### GET /v1/connectors/{platform}/actions – List supported actions

~~~rust
use catchr::Catchr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::new(std::env::var("CATCHR_API_KEY")?)?;
    println!("{:?}", client.list_connector_actions("facebook-ads").await?);
    Ok(())
}
~~~

### GET /v1/connectors/{platform}/actions/{id} – Describe an available action

~~~rust
use catchr::Catchr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::new(std::env::var("CATCHR_API_KEY")?)?;
    println!("{:?}", client.get_connector_action("facebook-ads", "unknown").await?);
    Ok(())
}
~~~

### GET /v1/connectors/{platform}/destination – Describe destination job options

~~~rust
use catchr::Catchr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::new(std::env::var("CATCHR_API_KEY")?)?;
    println!("{:?}", client.get_connector_destination("big-query").await?);
    Ok(())
}
~~~

### GET /v1/connectors/{platform}/source/fields – Search fields for a connector, report or connected account

~~~rust
use catchr::Catchr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::new(std::env::var("CATCHR_API_KEY")?)?;
    println!("{:?}", client.list_connector_fields("amazon-ads", &catchr::ListConnectorFieldsParams { kind: Some("metric".into()), limit: Some(2), options: serde_json::from_str(r#"{"report":"SPONSORED_PRODUCTS"}"#)?, ..Default::default() }).await?);
    Ok(())
}
~~~

### GET /v1/connectors/{platform}/source/fields/{id} – Describe one field for the selected context

~~~rust
use catchr::Catchr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::new(std::env::var("CATCHR_API_KEY")?)?;
    println!("{:?}", client.get_connector_field("shopify", "customer/city", &catchr::GetConnectorFieldParams::default()).await?);
    Ok(())
}
~~~

### GET /v1/destinations – List configured export destinations

~~~rust
use catchr::Catchr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::new(std::env::var("CATCHR_API_KEY")?)?;
    println!("{:?}", client.list_destinations(&catchr::ListDestinationsParams { platform: Some("big-query".into()), ..Default::default() }).await?);
    Ok(())
}
~~~

### GET /v1/destinations/{id} – Inspect a destination and its public settings

~~~rust
use catchr::Catchr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::new(std::env::var("CATCHR_API_KEY")?)?;
    println!("{:?}", client.get_destination("1").await?);
    Ok(())
}
~~~

### GET /v1/me – Identify the organization associated with the API key

~~~rust
use catchr::Catchr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::new(std::env::var("CATCHR_API_KEY")?)?;
    println!("{:?}", client.me().await?);
    Ok(())
}
~~~

### GET /v1/usage – Get organization usage and limits for the last 30 days

~~~rust
use catchr::Catchr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::new(std::env::var("CATCHR_API_KEY")?)?;
    println!("{:?}", client.usage().await?);
    Ok(())
}
~~~

### POST /v1/query – Query one or more accounts as JSON or CSV

~~~rust
use catchr::Catchr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::new(std::env::var("CATCHR_API_KEY")?)?;
    println!("{:?}", client.query(&serde_json::from_str::<catchr::models::Query>(r#"{"platform": "facebook-ads", "accounts": [{"id": "act_111", "source_id": "1"}], "date": "LAST_7_DAYS", "fields": ["campaign_name", "clicks"], "filters": [{"field": "clicks", "type": "greater_than", "value": 0}], "format": "json"}"#)?).await?);
    Ok(())
}
~~~

### GET /v1/sources – List configured sources and account counts

~~~rust
use catchr::Catchr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::new(std::env::var("CATCHR_API_KEY")?)?;
    println!("{:?}", client.list_sources(&catchr::ListSourcesParams { include: Some("accounts".into()), ..Default::default() }).await?);
    Ok(())
}
~~~

### GET /v1/sources/{id} – Inspect a configured source

~~~rust
use catchr::Catchr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::new(std::env::var("CATCHR_API_KEY")?)?;
    println!("{:?}", client.get_source("1", &catchr::GetSourceParams { include: Some("accounts".into()) }).await?);
    Ok(())
}
~~~

### GET /v1/sources/{id}/accounts – List accounts with activation relative to one source

~~~rust
use catchr::Catchr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::new(std::env::var("CATCHR_API_KEY")?)?;
    println!("{:?}", client.list_source_accounts("1", &catchr::ListSourceAccountsParams { scope: Some("inactive".into()), ..Default::default() }).await?);
    Ok(())
}
~~~

## Verify the checkout

Before customizing the sample, run `python3 verify.py` with the prerequisites
above and Python 3.10+ with venv. Rust builds also need rustfmt and clippy.
The local test server uses synthetic credentials and checks the campaign output.

Generated from [Catchr OpenAPI 1.0.0](openapi.json).
Contract SHA-256 `70666aa7499c4f8496fd678da5dc11853b44102decf1cc765fd8abcd124e4efe`.
