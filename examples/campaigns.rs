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
