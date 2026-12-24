use catchr::Catchr;
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::with_base_url(env::var("CATCHR_API_KEY")?, &env::var("CATCHR_BASE_URL")?)?;
    let output = if env::args().nth(1).as_deref() == Some("usage") {
        serde_json::to_string(&client.usage().await?)?
    } else {
        serde_json::to_string(&client.me().await?)?
    };
    println!("{output}");
    Ok(())
}
