use catchr::Catchr;
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::with_base_url(env::var("CATCHR_API_KEY")?, &env::var("CATCHR_BASE_URL")?)?;
    println!("{}", serde_json::to_string(&client.me().await?)?);
    Ok(())
}
