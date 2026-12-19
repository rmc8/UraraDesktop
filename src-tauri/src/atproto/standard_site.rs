use std::collections::HashMap;
use std::sync::Arc;

use atrium_api::client::AtpServiceClient;
use atrium_api::com::atproto::repo::{get_record, list_records};
use atrium_api::types::string::{AtIdentifier, Nsid, RecordKey};
use atrium_api::types::{LimitedNonZeroU8, Object, Unknown};
use atrium_common::resolver::Resolver;
use atrium_identity::did::{CommonDidResolver, CommonDidResolverConfig, DEFAULT_PLC_DIRECTORY_URL};
use atrium_identity::handle::{
    AtprotoHandleResolver, AtprotoHandleResolverConfig, DohDnsTxtResolver, DohDnsTxtResolverConfig,
};
use atrium_identity::identity_resolver::{
    IdentityResolver, IdentityResolverConfig, ResolvedIdentity,
};
use atrium_xrpc_client::reqwest::ReqwestClient;
use serde::Serialize;
use serde_json::Value;

use crate::atproto::timeline::is_http_url;
use crate::atproto::viewer::HttpClient;
use crate::error::AppError;

const DOCUMENT_COLLECTION: &str = "site.standard.document";
const PUBLICATION_COLLECTION: &str = "site.standard.publication";
const DOCUMENT_SCAN_LIMIT: u8 = 50;
const MAX_ARTICLES: usize = 3;
const DOH_SERVICE_URL: &str = "https://cloudflare-dns.com/dns-query";

/// One Standard.site article published by a profile.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StandardSiteArticle {
    pub uri: String,
    pub title: String,
    pub url: String,
    pub site_uri: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_at: Option<String>,
}

struct RawDocument {
    uri: String,
    site: String,
    title: String,
    path: String,
    description: Option<String>,
    published_at: Option<String>,
}

struct Publication {
    url: String,
    name: Option<String>,
}

fn sort_documents_newest_first(documents: &mut [RawDocument]) {
    documents.sort_by(|left, right| right.published_at.cmp(&left.published_at));
}

fn text(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn parse_document(uri: &str, value: &Value) -> Option<RawDocument> {
    let title = text(value.get("title"))?;
    let site = text(value.get("site"))?;
    let path = value
        .get("path")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_string();
    Some(RawDocument {
        uri: uri.to_string(),
        site,
        title,
        path,
        description: text(value.get("description")),
        published_at: text(value.get("publishedAt")),
    })
}

fn publication_rkey<'a>(site: &'a str, owner_did: &str) -> Option<&'a str> {
    let prefix = format!("at://{owner_did}/{PUBLICATION_COLLECTION}/");
    let rkey = site.strip_prefix(&prefix)?;
    (!rkey.is_empty() && !rkey.contains('/')).then_some(rkey)
}

fn document_url(base: &str, path: &str) -> Option<String> {
    let base = base.trim().trim_end_matches('/');
    if !is_http_url(base) {
        return None;
    }
    let path = path.trim();
    let url = if path.is_empty() {
        base.to_string()
    } else if path.starts_with('/') {
        format!("{base}{path}")
    } else {
        format!("{base}/{path}")
    };
    is_http_url(&url).then_some(url)
}

async fn resolve_identity(actor: &str) -> Option<ResolvedIdentity> {
    let http_client = Arc::new(HttpClient::default());
    let did_resolver = CommonDidResolver::new(CommonDidResolverConfig {
        plc_directory_url: DEFAULT_PLC_DIRECTORY_URL.to_string(),
        http_client: Arc::clone(&http_client),
    });
    let dns_txt_resolver = DohDnsTxtResolver::new(DohDnsTxtResolverConfig {
        service_url: DOH_SERVICE_URL.to_string(),
        http_client: Arc::clone(&http_client),
    });
    let handle_resolver = AtprotoHandleResolver::new(AtprotoHandleResolverConfig {
        dns_txt_resolver,
        http_client,
    });
    let resolver = IdentityResolver::new(IdentityResolverConfig {
        did_resolver,
        handle_resolver,
    });
    resolver.resolve(actor).await.ok()
}

async fn resolve_publication(
    client: &AtpServiceClient<ReqwestClient>,
    owner_did: &str,
    site: &str,
) -> Option<Publication> {
    let site = site.trim();
    if is_http_url(site) {
        return Some(Publication {
            url: site.trim_end_matches('/').to_string(),
            name: None,
        });
    }
    let rkey = publication_rkey(site, owner_did)?;
    let params = get_record::ParametersData {
        cid: None,
        collection: Nsid::new(PUBLICATION_COLLECTION.into()).ok()?,
        repo: owner_did.parse::<AtIdentifier>().ok()?,
        rkey: rkey.parse::<RecordKey>().ok()?,
    };
    let output = client
        .service
        .com
        .atproto
        .repo
        .get_record(params.into())
        .await
        .ok()?;
    let value = unknown_to_json(output.data.value)?;
    let url = text(value.get("url"))?;
    if !is_http_url(&url) {
        return None;
    }
    Some(Publication {
        url: url.trim_end_matches('/').to_string(),
        name: text(value.get("name")),
    })
}

fn unknown_to_json(value: Unknown) -> Option<Value> {
    serde_json::to_value(value).ok()
}

/// List the latest Standard.site articles published by an actor.
///
/// Resolves the actor's PDS from their DID document and queries the public
/// `listRecords` / `getRecord` endpoints. Publication details are only resolved
/// for publications owned by the same DID; loose documents with an HTTP `site`
/// fall back to that URL.
///
/// # Errors
///
/// Returns [`AppError::StandardSite`] when the actor cannot be resolved or the
/// document listing request fails.
pub async fn fetch_profile_articles(actor: &str) -> Result<Vec<StandardSiteArticle>, AppError> {
    let actor = actor.trim();
    if actor.is_empty() {
        return Err(AppError::StandardSite("actor is required".into()));
    }
    let identity = resolve_identity(actor)
        .await
        .ok_or_else(|| AppError::StandardSite("could not resolve actor".into()))?;
    let repo = identity
        .did
        .parse::<AtIdentifier>()
        .map_err(|error| AppError::StandardSite(error.to_string()))?;
    let collection = Nsid::new(DOCUMENT_COLLECTION.into())
        .map_err(|error| AppError::StandardSite(error.into()))?;
    let limit =
        LimitedNonZeroU8::<100>::try_from(DOCUMENT_SCAN_LIMIT).map_err(AppError::StandardSite)?;
    let params = list_records::ParametersData {
        collection,
        cursor: None,
        limit: Some(limit),
        repo,
        // listRecords already returns newest records first by default.
        reverse: None,
    };
    let client = AtpServiceClient::new(ReqwestClient::new(&identity.pds));
    let output = client
        .service
        .com
        .atproto
        .repo
        .list_records(params.into())
        .await
        .map_err(|error| AppError::StandardSite(error.to_string()))?;

    let mut documents = output
        .data
        .records
        .into_iter()
        .filter_map(|record| {
            let Object { data: record, .. } = record;
            let value = unknown_to_json(record.value)?;
            parse_document(&record.uri, &value)
        })
        .collect::<Vec<_>>();
    sort_documents_newest_first(&mut documents);
    documents.truncate(MAX_ARTICLES);

    let mut publications: HashMap<String, Option<Publication>> = HashMap::new();
    let mut articles = Vec::with_capacity(documents.len());
    for document in documents {
        if !publications.contains_key(&document.site) {
            let publication = resolve_publication(&client, &identity.did, &document.site).await;
            publications.insert(document.site.clone(), publication);
        }
        let Some(Publication { url, name }) =
            publications.get(&document.site).and_then(Option::as_ref)
        else {
            continue;
        };
        let Some(url) = document_url(url, &document.path) else {
            continue;
        };
        articles.push(StandardSiteArticle {
            uri: document.uri,
            title: document.title,
            url,
            site_uri: document.site,
            site_name: name.clone(),
            description: document.description,
            published_at: document.published_at,
        });
    }
    Ok(articles)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_documents_and_rejects_missing_required_fields() {
        let value = serde_json::json!({
            "site": "at://did:plc:alice/site.standard.publication/main",
            "title": "  An article  ",
            "path": "/posts/one",
            "description": "Summary",
            "publishedAt": "2026-02-03T00:00:00.000Z"
        });
        let document =
            parse_document("at://did:plc:alice/site.standard.document/a1", &value).unwrap();
        assert_eq!(document.title, "An article");
        assert_eq!(document.path, "/posts/one");
        assert_eq!(document.description.as_deref(), Some("Summary"));
        assert_eq!(
            document.published_at.as_deref(),
            Some("2026-02-03T00:00:00.000Z")
        );

        assert!(
            parse_document(
                "at://did:plc:alice/site.standard.document/a2",
                &serde_json::json!({"site": "https://example.com"})
            )
            .is_none()
        );
        assert!(
            parse_document(
                "at://did:plc:alice/site.standard.document/a3",
                &serde_json::json!({"title": "Missing site"})
            )
            .is_none()
        );
    }

    #[test]
    fn sorts_documents_newest_first_with_undated_last() {
        let document = |title: &str, published_at: Option<&str>| RawDocument {
            uri: format!("at://did:plc:alice/site.standard.document/{title}"),
            site: "https://example.com".into(),
            title: title.into(),
            path: String::new(),
            description: None,
            published_at: published_at.map(str::to_string),
        };
        let mut documents = vec![
            document("old", Some("2025-01-01T00:00:00.000Z")),
            document("undated", None),
            document("new", Some("2026-02-03T00:00:00.000Z")),
        ];
        sort_documents_newest_first(&mut documents);
        assert_eq!(
            documents
                .iter()
                .map(|document| document.title.as_str())
                .collect::<Vec<_>>(),
            vec!["new", "old", "undated"]
        );
    }

    #[test]
    fn resolves_owned_publication_rkeys_only() {
        let site = "at://did:plc:alice/site.standard.publication/pub1";
        assert_eq!(publication_rkey(site, "did:plc:alice"), Some("pub1"));
        assert_eq!(publication_rkey(site, "did:plc:other"), None);
        assert_eq!(
            publication_rkey(
                "at://did:plc:alice/site.standard.document/doc1",
                "did:plc:alice"
            ),
            None
        );
        assert_eq!(
            publication_rkey(
                "at://did:plc:alice/site.standard.publication/a/b",
                "did:plc:alice"
            ),
            None
        );
    }

    #[test]
    fn joins_document_paths_safely() {
        assert_eq!(
            document_url("https://blog.example.com/", "/posts/one").as_deref(),
            Some("https://blog.example.com/posts/one")
        );
        assert_eq!(
            document_url("https://blog.example.com/base", "posts/two").as_deref(),
            Some("https://blog.example.com/base/posts/two")
        );
        assert_eq!(
            document_url("https://blog.example.com", "").as_deref(),
            Some("https://blog.example.com")
        );
        assert_eq!(document_url("javascript:alert(1)", "/x"), None);
    }

    #[test]
    fn converts_unknown_record_values_to_json() {
        let unknown: Unknown = serde_json::from_value(serde_json::json!({
            "$type": "site.standard.document",
            "site": "https://example.com",
            "title": "Title",
            "publishedAt": "2026-01-01T00:00:00.000Z"
        }))
        .unwrap();
        let value = unknown_to_json(unknown).unwrap();
        assert_eq!(value["title"], "Title");
    }
}
