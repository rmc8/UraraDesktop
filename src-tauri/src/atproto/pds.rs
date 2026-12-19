use url::Url;

fn is_pds_service(service: &serde_json::Value) -> bool {
    let service_type = service.get("type").and_then(serde_json::Value::as_str);
    let service_id = service.get("id").and_then(serde_json::Value::as_str);
    service_type.is_some_and(|kind| kind.contains("AtprotoPersonalDataServer"))
        || service_id.is_some_and(|id| id.ends_with("#atproto_pds"))
}

/// Return the PDS endpoint from a DID document when it is a valid HTTPS URL.
pub(crate) fn pds_endpoint(doc: &serde_json::Value) -> Option<Url> {
    let services = doc.get("service")?.as_array()?;
    for service in services {
        if !is_pds_service(service) {
            continue;
        }
        let Some(endpoint) = service
            .get("serviceEndpoint")
            .and_then(serde_json::Value::as_str)
        else {
            continue;
        };
        let Ok(url) = Url::parse(endpoint.trim()) else {
            continue;
        };
        if url.scheme() != "https" {
            continue;
        }
        return Some(url);
    }
    None
}

/// Return the PDS endpoint string without a trailing slash.
pub(crate) fn pds_endpoint_string(doc: &serde_json::Value) -> Option<String> {
    pds_endpoint(doc).map(|url| url.as_str().trim_end_matches('/').to_string())
}

/// Return the PDS host name used in service-auth audience claims.
pub(crate) fn pds_host(doc: &serde_json::Value) -> Option<String> {
    pds_endpoint(doc).and_then(|url| url.host_str().map(str::to_string))
}
