# Catchr Rust SDK

Private preview of the Catchr public API. Build from this checkout with `cargo build --locked`.
Use a company API key from the environment. Keep it out of source control.
The server must support public API v1.

~~~rust
use catchr::Catchr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::new(std::env::var("CATCHR_API_KEY")?)?;
    println!("{:?}", client.me().await?);
    Ok(())
}
~~~


Run `python3 verify.py` to build and exercise the client against a local test server.
No real credentials are required.

Generated from Catchr public OpenAPI 1.0.0 by Atome.
Submit changes to the generation templates there. The bundled contract SHA-256 is
`85815083242d3a2993222139309769730e4ddbf4e7dd6d7169f8289d765fd757`.
