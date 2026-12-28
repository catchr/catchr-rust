use catchr::Catchr;
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Catchr::with_base_url(env::var("CATCHR_API_KEY")?, &env::var("CATCHR_BASE_URL")?)?;
    let output = match env::args().nth(1).as_deref().unwrap_or("me") {
        "usage" => serde_json::to_string(&client.usage().await?)?,
        "me" => serde_json::to_string(&client.me().await?)?,
        "listAccounts" => serde_json::to_string(&client.list_accounts(&catchr::ListAccountsParams { scope: Some("available".into()), platform: Some("facebook-ads".into()), ..Default::default() }).await?)?,
        "getAccount" => serde_json::to_string(&client.get_account("facebook-ads", "act_111").await?)?,
        "query_json" => serde_json::to_string(&client.query(&serde_json::from_str::<catchr::models::Query>(r#"{"platform": "facebook-ads", "accounts": [{"id": "act_111", "source_id": "1"}], "date": "LAST_7_DAYS", "fields": ["campaign_name", "clicks"], "filters": [{"field": "clicks", "type": "greater_than", "value": 0}], "format": "json"}"#)?).await?)?,
        "query_csv" => serde_json::to_string(&client.query(&serde_json::from_str::<catchr::models::Query>(r#"{"platform": "facebook-ads", "accounts": [{"id": "act_111", "source_id": "1"}], "date": "LAST_7_DAYS", "fields": ["campaign_name", "clicks"], "filters": [{"field": "clicks", "type": "greater_than", "value": 0}], "format": "csv"}"#)?).await?)?,
        "unified_fields" => serde_json::to_string(&client.unified_fields(&serde_json::from_str::<catchr::models::UnifiedFields>(r#"{"accounts": [{"id": "1234567890", "source_id": "2"}, {"id": "act_111", "source_id": "1"}]}"#)?).await?)?,
        "unified_query_json" => serde_json::to_string(&client.unified_query(&serde_json::from_str::<catchr::models::UnifiedQuery>(r#"{"accounts": [{"id": "1234567890", "source_id": "2"}, {"id": "act_111", "source_id": "1"}], "date": "LAST_7_DAYS", "fields": ["cost_per_click"], "format": "json"}"#)?).await?)?,
        "unified_query_csv" => serde_json::to_string(&client.unified_query(&serde_json::from_str::<catchr::models::UnifiedQuery>(r#"{"accounts": [{"id": "1234567890", "source_id": "2"}, {"id": "act_111", "source_id": "1"}], "date": "LAST_7_DAYS", "fields": ["cost_per_click"], "format": "csv"}"#)?).await?)?,
        "listConnectors" => serde_json::to_string(&client.list_connectors(&catchr::ListConnectorsParams { category: Some("ads".into()), capability: Some("source".into()) }).await?)?,
        "getConnector" => serde_json::to_string(&client.get_connector("facebook-ads").await?)?,
        "listConnectorActions" => serde_json::to_string(&client.list_connector_actions("facebook-ads").await?)?,
        "getConnectorAction" => serde_json::to_string(&client.get_connector_action("facebook-ads", "unknown").await?)?,
        "getConnectorDestination" => serde_json::to_string(&client.get_connector_destination("big-query").await?)?,
        "listConnectorFields" => serde_json::to_string(&client.list_connector_fields("amazon-ads", &catchr::ListConnectorFieldsParams { kind: Some("metric".into()), limit: Some(2), options: serde_json::from_str(r#"{"report":"SPONSORED_PRODUCTS"}"#)?, ..Default::default() }).await?)?,
        "getConnectorField" => serde_json::to_string(&client.get_connector_field("shopify", "customer/city", &catchr::GetConnectorFieldParams::default()).await?)?,
        "listDestinations" => serde_json::to_string(&client.list_destinations(&catchr::ListDestinationsParams { platform: Some("big-query".into()), ..Default::default() }).await?)?,
        "getDestination" => serde_json::to_string(&client.get_destination("1").await?)?,
        "listSources" => serde_json::to_string(&client.list_sources(&catchr::ListSourcesParams { include: Some("accounts".into()), ..Default::default() }).await?)?,
        "getSource" => serde_json::to_string(&client.get_source("1", &catchr::GetSourceParams { include: Some("accounts".into()) }).await?)?,
        "listSourceAccounts" => serde_json::to_string(&client.list_source_accounts("1", &catchr::ListSourceAccountsParams { scope: Some("inactive".into()), ..Default::default() }).await?)?,
        "sourceFields" => serde_json::to_string(&client.list_connector_fields("shopify", &catchr::ListConnectorFieldsParams { source_id: Some("123".into()), account_id: Some("456".into()), ..Default::default() }).await?)?,
        "sourceField" => serde_json::to_string(&client.get_connector_field("shopify", "clicks", &catchr::GetConnectorFieldParams { source_id: Some("123".into()), account_id: Some("456".into()), ..Default::default() }).await?)?,
        "fieldOptions" => serde_json::to_string(&client.list_connector_fields("facebook-ads", &catchr::ListConnectorFieldsParams {
        options: serde_json::from_str(r#"{"attribution_window": ["1d_click", "1d_view"], "use_account_attribution_setting": false}"#)?, ..Default::default()
    }).await?)?,
        "integerOption" => serde_json::to_string(&client.list_connector_fields("ahrefs", &catchr::ListConnectorFieldsParams {
        options: [("result_limit".into(), catchr::SourceOption::Integer(100))].into(), ..Default::default()
    }).await?)?,
        _ => return Err("unknown example".into()),
    };
    println!("{output}");
    Ok(())
}
