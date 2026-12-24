# Catchr Rust SDK

Private preview of the Catchr public API. Build from this checkout with `cargo build --locked`.

## Identify your organization

Supply `CATCHR_API_KEY` through your environment or secret manager. Keep the key
out of source control and browser code. Use a server with Catchr public API v1
enabled. The example calls `GET /v1/me` and returns the company linked to the key.

~~~rust
use catchr::Catchr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::new(std::env::var("CATCHR_API_KEY")?)?;
    println!("{:?}", client.me().await?);
    Ok(())
}
~~~

A successful response contains an organization with a string ID and a name.

~~~json
{"organization":{"id":"12345","name":"Acme Agency"}}
~~~

If you receive HTTP 401, check that the key is current. Replace it if someone
regenerated the company key. If the organization is unexpected, check which
company supplied your key before making further requests.

## Verify the checkout

Run `python3 verify.py` to build and exercise the client against a local test server.
No real credentials are required.

Generated from Catchr public OpenAPI 1.0.0 by Atome.
Submit changes to the generation templates there. The bundled contract SHA-256 is
`85815083242d3a2993222139309769730e4ddbf4e7dd6d7169f8289d765fd757`.
