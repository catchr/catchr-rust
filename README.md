# Catchr Rust SDK

Private preview of the Catchr public API. Build from this checkout with `cargo build --locked`.

## Discover connectors and check organization usage

Supply `CATCHR_API_KEY` through your environment or secret manager. Keep the key
out of source control and browser code. Use a server with Catchr public API v1
enabled. Run each example separately. The lookup for an unknown action
demonstrates HTTP 404.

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

The identity response contains an organization with a string ID and a name.

~~~json
{"organization":{"id":"12345","name":"Acme Agency"}}
~~~

The usage response covers the rolling last 30 days. Each summary contains `used`
and `limit` for platforms and accounts. A null limit means unlimited capacity.
Identify an account by its platform and ID. See `usage.json` for a complete example.

If you receive HTTP 401, check that the key is current. Replace it if someone
regenerated the company key. If the organization is unexpected, check which
company supplied your key before making further requests.

## Verify the checkout

Run `python3 verify.py` to build and exercise the client against a local test server.
No real credentials are required.

Generated from Catchr public OpenAPI 1.0.0 by Atome.
Submit changes to the generation templates there. The bundled contract SHA-256 is
`3a0e5a5f946de23e78aa6e54f07ef5bce6347b277067693ff1c81f8df2c2d782`.
