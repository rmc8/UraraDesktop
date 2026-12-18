use serde::Serialize;
use serde_json::Value;

const SUMMARY_URL: &str = "https://status.bsky.app/summary.json";

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BskyIncident {
    pub id: String,
    pub title: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BskyStatusResponse {
    pub ok: bool,
    pub incident: Option<BskyIncident>,
}

fn extract_incident(summary: &Value) -> Option<BskyIncident> {
    let mut latest: Option<BskyIncident> = None;
    let mut latest_started = String::new();

    let candidates = summary
        .get("activeIncidents")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|incident| incident.get("status").and_then(Value::as_str) != Some("RESOLVED"))
        .map(|incident| {
            (
                incident.get("id"),
                incident.get("name"),
                incident.get("url"),
                incident.get("started"),
            )
        })
        .chain(
            summary
                .get("activeMaintenances")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter(|item| item.get("status").and_then(Value::as_str) == Some("INPROGRESS"))
                .map(|item| {
                    (
                        item.get("id"),
                        item.get("name"),
                        item.get("url"),
                        item.get("start"),
                    )
                }),
        );

    for (id, name, url, started) in candidates {
        let Some(id) = id.and_then(Value::as_str) else {
            continue;
        };
        let Some(name) = name.and_then(Value::as_str) else {
            continue;
        };
        let started_at = started.and_then(Value::as_str).unwrap_or("");
        if latest.is_none() || started_at > latest_started.as_str() {
            latest_started = started_at.to_string();
            latest = Some(BskyIncident {
                id: id.to_string(),
                title: Some(name.to_string()),
                url: url
                    .and_then(Value::as_str)
                    .filter(|value| value.starts_with("https://"))
                    .map(str::to_string),
            });
        }
    }

    if latest.is_some() {
        return latest;
    }

    if let Some(page_status) = summary
        .get("page")
        .and_then(|page| page.get("status"))
        .and_then(Value::as_str)
        && page_status != "UP"
    {
        return Some(BskyIncident {
            id: format!("page:{page_status}"),
            title: None,
            url: None,
        });
    }
    None
}

/// Fetch the Bluesky service status summary.
///
/// # Errors
///
/// Never returns an error; network failures are represented as `ok: false`.
pub async fn fetch_bsky_status() -> BskyStatusResponse {
    let Ok(client) = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .build()
    else {
        return BskyStatusResponse {
            ok: false,
            incident: None,
        };
    };
    let Ok(response) = client.get(SUMMARY_URL).send().await else {
        return BskyStatusResponse {
            ok: false,
            incident: None,
        };
    };
    if !response.status().is_success() {
        return BskyStatusResponse {
            ok: false,
            incident: None,
        };
    }
    let Ok(summary) = response.json::<Value>().await else {
        return BskyStatusResponse {
            ok: false,
            incident: None,
        };
    };
    BskyStatusResponse {
        ok: true,
        incident: extract_incident(&summary),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_active_incident_and_ignores_resolved() {
        let summary = serde_json::json!({
            "page": { "status": "HASISSUES" },
            "activeIncidents": [
                { "id": "old", "name": "Old", "status": "RESOLVED", "started": "2026-01-01T00:00:00Z" },
                { "id": "new", "name": "Delay", "status": "INVESTIGATING", "url": "https://status.bsky.app/new", "started": "2026-02-01T00:00:00Z" }
            ]
        });
        let incident = extract_incident(&summary).unwrap();
        assert_eq!(incident.id, "new");
        assert_eq!(incident.title.as_deref(), Some("Delay"));
        assert_eq!(incident.url.as_deref(), Some("https://status.bsky.app/new"));
    }

    #[test]
    fn falls_back_to_page_status_when_not_up() {
        let summary = serde_json::json!({ "page": { "status": "MAJOROUTAGE" } });
        let incident = extract_incident(&summary).unwrap();
        assert_eq!(incident.id, "page:MAJOROUTAGE");
        assert_eq!(
            extract_incident(&serde_json::json!({ "page": { "status": "UP" } })),
            None
        );
    }
}
