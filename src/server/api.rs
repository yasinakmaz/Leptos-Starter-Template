use leptos::prelude::*;

#[server(GetTimestamp, "/api")]
pub async fn get_timestamp() -> Result<String, ServerFnError> {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    Ok(format!("Unix epoch +{secs}s"))
}
