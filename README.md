# Catchr Rust SDK

[![Client checks](https://github.com/catchr/catchr-rust/actions/workflows/client.yml/badge.svg?branch=main)](https://github.com/catchr/catchr-rust/actions/workflows/client.yml)
[![Latest version](https://img.shields.io/crates/v/catchr-sdk)](https://crates.io/crates/catchr-sdk)
[![License MIT](https://img.shields.io/badge/license-MIT-7d41f5)](LICENSE)
[![API v1](https://img.shields.io/badge/Catchr_API-v1-1c1642)](https://docs.catchr.io/api/)

**One marketing data API for async pipelines and AI tools.**

Build a Rust service that answers campaign questions across ad platforms. Use the async client to fetch data and return JSON rows to an agent or CSV to a reporting job.

[Get started](#install) · [API reference](https://docs.catchr.io/api/) · [AI & MCP](https://docs.catchr.io/ai/) · [Open Catchr](https://app.catchr.io/)

[![Catchr connects Google Ads, Meta Ads, Google Analytics, TikTok, Shopify and LinkedIn to Claude, ChatGPT, Looker Studio, Power BI, Google Sheets, BigQuery and the Catchr API.](assets/catchr.png)](https://www.catchr.io/)

## Install

~~~sh
cargo add catchr-sdk --rename catchr
~~~

[Set up your workspace](#verify-your-workspace) to make your first request.
The examples below use the [source checkout](#install-from-source) and its sample files.

## Which campaigns got clicks in the last seven days?

The [campaign example](examples/campaigns.rs) reads [query.json](query.json) and returns
Facebook Ads campaigns with at least one click in the last seven complete days.
[Install from source](#install-from-source), then [run the example](#run-the-campaign-report) with your own account.

~~~rust
use catchr::Catchr;
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::with_base_url(
        env::var("CATCHR_API_KEY")?,
        &env::var("CATCHR_BASE_URL").unwrap_or_else(|_| "https://api.catchr.io/v1".into()),
    )?;
    let query = serde_json::from_str(&std::fs::read_to_string("query.json")?)?;
    println!(
        "{}",
        serde_json::to_string(&client.analytics().query(&query).await?)?
    );
    Ok(())
}
~~~

Example response

~~~json
[{"campaign_name":"Paris, France","clicks":12}]
~~~

### Build a campaign lookup tool

Accept an account and a date range, check access in your service and return only the campaign metrics the agent needs. Keep the CSV export available for review.

## Give your agent the numbers behind the answer

Use the [source catalog](https://docs.catchr.io/sources/) to find the fields each
platform supports. Connect your accounts once in Catchr and use one workspace key
to query them. Your application controls which results reach the model.

For an assistant that can call Catchr directly, [connect via MCP](https://docs.catchr.io/ai/)
and try this prompt with an authorized Facebook Ads account.

> Compare campaign clicks over the last seven complete days with the seven days before that.
> Show the three largest drops, both click counts and the dates you used.
> Flag missing data separately from zero clicks.

To reproduce the comparison in code, remove the positive-click filter from
the sample and request both periods separately. A campaign missing from one response needs a closer look.

## Install from source

You need Git and Rust 1.91.1 and Cargo. Clone the repository to get the client,
the campaign example and its sample query.
To try the client without a live key, [run the local checks](#verify-the-checkout)
before editing the sample.

~~~sh
git clone https://github.com/catchr/catchr-rust.git
cd catchr-rust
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

## Run the campaign report

[Find your active Facebook Ads account and source](https://docs.catchr.io/api/query/).
Replace `act_111` and `1` in [query.json](query.json) with those IDs.

~~~sh
cargo run --locked --example campaigns
~~~

An empty array means no rows matched. Check the date range and filters.
For HTTP 401, verify the workspace and replace stale keys. For HTTP 404,
check the requested identifier and whether the connector supports the action.

## Explore the Catchr developer tools

[Python](https://github.com/catchr/catchr-python) · [TypeScript](https://github.com/catchr/catchr-typescript) · [PHP](https://github.com/catchr/catchr-php) · [Rust](https://github.com/catchr/catchr-rust) · [CLI](https://github.com/catchr/catchr-cli)

[Browse the documentation](https://docs.catchr.io/)
or [start your free trial](https://app.catchr.io/) to connect your first account.

[Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md)

## Verify the checkout

Before customizing the sample, run `python3 verify.py` with the prerequisites
above and Python 3.10+ with venv. Rust builds also need rustfmt and clippy.
The local test server uses synthetic credentials and checks the campaign output.

## Support and license

[Open an issue](https://github.com/catchr/catchr-rust/issues/new/choose) with a reproducible example using
synthetic data. [Report security issues privately](SECURITY.md).

Catchr distributes this SDK under the [MIT License](LICENSE).

Generated from [Catchr OpenAPI 1.0.0](openapi.json).
Contract SHA-256 `84b06a7a7869469a3de0a4efc17024dc3ad72f43dfba5224e4e3335f40daa987`.
