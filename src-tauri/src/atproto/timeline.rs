use std::collections::{HashMap, HashSet};

use atrium_api::app::bsky::actor::defs::PreferencesItem;
use atrium_api::app::bsky::actor::get_preferences;
use atrium_api::app::bsky::bookmark::get_bookmarks;
use atrium_api::app::bsky::feed::defs::FeedViewPost;
use atrium_api::app::bsky::feed::{
    get_actor_likes, get_feed, get_feed_generators, get_list_feed, get_posts, get_timeline,
    search_posts_v2,
};
use atrium_api::app::bsky::graph::get_lists;
use atrium_api::com::atproto::repo::list_records;
use atrium_api::types::string::{AtIdentifier, Nsid};
use atrium_api::types::{Object, Union};

use crate::atproto::social::{fetch_author_feed, parse_actor};
use crate::atproto::viewer::ViewerAgent;
use crate::error::AppError;

mod mapper;
mod models;
#[cfg(test)]
mod tests;

pub(crate) use mapper::{is_http_url, map_post_view};
use mapper::{map_bookmark_view, map_feed_post};
pub use models::*;

/// Bluesky's curated Discover feed.
const DISCOVER_FEED_URI: &str =
    "at://did:plc:z72i7hdynmk6r22z27h6tvur/app.bsky.feed.generator/whats-hot";

/// Fetch one page of the requested feed using the active viewer agent.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the `AppView` request fails.
pub async fn fetch_timeline(
    agent: &ViewerAgent,
    feed_kind: TimelineFeed,
    cursor: Option<String>,
) -> Result<TimelinePage, AppError> {
    match feed_kind {
        TimelineFeed::Following => {
            let params = get_timeline::ParametersData {
                algorithm: None,
                cursor,
                limit: None,
                since: None,
            };
            let output = agent
                .get_timeline(params.into())
                .await
                .map_err(AppError::Timeline)?;
            Ok(page_from_feed(output.feed, output.cursor))
        }
        TimelineFeed::Discover => fetch_generator_page(agent, DISCOVER_FEED_URI, cursor).await,
        TimelineFeed::Bookmarks => {
            let params = get_bookmarks::ParametersData {
                cursor,
                limit: None,
            };
            let output = agent
                .get_bookmarks(params.into())
                .await
                .map_err(AppError::Timeline)?;
            Ok(TimelinePage {
                posts: output
                    .bookmarks
                    .into_iter()
                    .filter_map(map_bookmark_view)
                    .collect(),
                cursor: output.cursor,
            })
        }
        TimelineFeed::Feed { uri } => {
            validate_feed_uri(&uri)?;
            fetch_generator_page(agent, &uri, cursor).await
        }
        TimelineFeed::Author { actor } => fetch_author_feed(agent, &actor, cursor, None).await,
        TimelineFeed::Media { actor } => {
            let actor = match actor
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
            {
                Some(actor) => actor,
                None => {
                    let did = agent
                        .did()
                        .await
                        .ok_or_else(|| AppError::Timeline("no active session".into()))?;
                    let did_ref: &str = did.as_ref();
                    did_ref.to_string()
                }
            };
            fetch_author_feed(agent, &actor, cursor, Some("posts_with_media")).await
        }
        TimelineFeed::Likes { actor } => {
            let actor = resolve_actor(agent, actor.as_deref()).await?;
            let params = get_actor_likes::ParametersData {
                actor,
                cursor,
                limit: None,
            };
            let output = agent
                .get_actor_likes(params.into())
                .await
                .map_err(AppError::Timeline)?;
            Ok(page_from_feed(output.feed, output.cursor))
        }
        TimelineFeed::Replies { actor } => {
            let actor = resolve_actor(agent, actor.as_deref()).await?;
            fetch_replies_page(agent, actor, cursor).await
        }
        TimelineFeed::Reposts { actor } => {
            let actor = resolve_actor(agent, actor.as_deref()).await?;
            fetch_reposts_page(agent, actor, cursor).await
        }
        TimelineFeed::List { uri } => {
            validate_feed_uri(&uri)?;
            let params = get_list_feed::ParametersData {
                cursor,
                limit: None,
                list: uri,
                since: None,
            };
            let output = agent
                .get_list_feed(params.into())
                .await
                .map_err(AppError::Timeline)?;
            Ok(page_from_feed(output.feed, output.cursor))
        }
    }
}

async fn fetch_generator_page(
    agent: &ViewerAgent,
    uri: &str,
    cursor: Option<String>,
) -> Result<TimelinePage, AppError> {
    let params = get_feed::ParametersData {
        cursor,
        feed: uri.to_string(),
        limit: None,
    };
    let output = agent
        .get_feed(params.into())
        .await
        .map_err(AppError::Timeline)?;
    Ok(page_from_feed(output.feed, output.cursor))
}

pub(crate) fn page_from_feed(feed: Vec<FeedViewPost>, cursor: Option<String>) -> TimelinePage {
    TimelinePage {
        posts: feed.into_iter().filter_map(map_feed_post).collect(),
        cursor,
    }
}

fn validate_feed_uri(uri: &str) -> Result<(), AppError> {
    let valid = uri.starts_with("at://")
        && uri.len() <= 2048
        && !uri.chars().any(|c| c.is_whitespace() || c.is_control());
    if valid {
        Ok(())
    } else {
        Err(AppError::Timeline("invalid feed URI".into()))
    }
}

/// Load saved custom feeds (from `SavedFeedsPrefV2` / legacy prefs) and resolve
/// their display names with `getFeedGenerators`.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the preferences request fails.
pub async fn fetch_saved_feeds(agent: &ViewerAgent) -> Result<Vec<SavedFeedSummary>, AppError> {
    let preferences = agent
        .get_preferences(get_preferences::ParametersData {}.into())
        .await
        .map_err(AppError::Timeline)?;

    let mut uris = Vec::new();
    let mut seen = HashSet::new();
    for preference in preferences.preferences {
        match preference {
            Union::Refs(PreferencesItem::SavedFeedsPrefV2(pref)) => {
                let Object {
                    data: pref_data, ..
                } = *pref;
                for item in pref_data.items {
                    let Object { data: item, .. } = item;
                    if item.r#type == "feed"
                        && item.value != DISCOVER_FEED_URI
                        && seen.insert(item.value.clone())
                    {
                        uris.push(item.value);
                    }
                }
            }
            Union::Refs(PreferencesItem::SavedFeedsPref(pref)) => {
                let Object {
                    data: pref_data, ..
                } = *pref;
                for uri in pref_data.pinned.into_iter().chain(pref_data.saved) {
                    if uri.starts_with("at://")
                        && uri != DISCOVER_FEED_URI
                        && seen.insert(uri.clone())
                    {
                        uris.push(uri);
                    }
                }
            }
            _ => {}
        }
    }

    #[derive(Default)]
    struct FeedMeta {
        title: String,
        avatar: Option<String>,
        description: Option<String>,
        creator_handle: Option<String>,
    }

    let mut metas: HashMap<String, FeedMeta> = HashMap::new();
    for chunk in uris.chunks(25) {
        let params = get_feed_generators::ParametersData {
            feeds: chunk.to_vec(),
        };
        match agent.get_feed_generators(params.into()).await {
            Ok(output) => {
                for view in output.feeds {
                    let Object { data: view, .. } = view;
                    let title = view.display_name.trim().to_string();
                    if title.is_empty() {
                        continue;
                    }
                    let Object { data: creator, .. } = view.creator;
                    metas.insert(
                        view.uri,
                        FeedMeta {
                            title,
                            avatar: view.avatar.filter(|url| is_http_url(url)),
                            description: view
                                .description
                                .map(|value| value.trim().to_string())
                                .filter(|value| !value.is_empty()),
                            creator_handle: Some(creator.handle.as_str().to_string()),
                        },
                    );
                }
            }
            Err(error) => eprintln!("failed to resolve saved feed names: {error}"),
        }
    }

    Ok(uris
        .into_iter()
        .map(|uri| {
            // Leave unresolved names empty instead of leaking raw AT-URIs; the
            // client falls back to a localized "Custom feed" label.
            let meta = metas.remove(&uri).unwrap_or_default();
            SavedFeedSummary {
                uri,
                title: meta.title,
                avatar: meta.avatar,
                description: meta.description,
                creator_handle: meta.creator_handle,
            }
        })
        .collect())
}

/// Use an explicit actor from the column target, or the signed-in DID when
/// omitted (the built-in "my ..." columns).
async fn resolve_actor(agent: &ViewerAgent, actor: Option<&str>) -> Result<AtIdentifier, AppError> {
    if let Some(actor) = actor.map(str::trim).filter(|value| !value.is_empty()) {
        return parse_actor(actor).map_err(AppError::Timeline);
    }
    let did = agent
        .did()
        .await
        .ok_or_else(|| AppError::Timeline("no active session".into()))?;
    Ok(AtIdentifier::from(did))
}

/// One page of the signed-in account's replies via `searchPostsV2`.
async fn fetch_replies_page(
    agent: &ViewerAgent,
    actor: AtIdentifier,
    cursor: Option<String>,
) -> Result<TimelinePage, AppError> {
    let params = search_posts_v2::ParametersData {
        all_time: Some(true),
        authors: Some(vec![actor]),
        cursor,
        domains: None,
        embedded_at_uris: None,
        exclude_authors: None,
        exclude_domains: None,
        exclude_embedded_at_uris: None,
        exclude_hashtags: None,
        exclude_languages: None,
        exclude_mentions: None,
        exclude_replies: None,
        exclude_urls: None,
        following: None,
        has_media: None,
        has_video: None,
        hashtags: None,
        languages: None,
        limit: None,
        mentions: None,
        query: None,
        query_language: None,
        replies_only: Some(true),
        reply_parent_uri: None,
        since: None,
        sort: Some("recent".into()),
        thread_root_uri: None,
        until: None,
        urls: None,
    };
    let output = agent
        .search_posts_v2(params.into())
        .await
        .map_err(AppError::Timeline)?;
    Ok(TimelinePage {
        posts: output.posts.into_iter().filter_map(map_post_view).collect(),
        cursor: output.cursor,
    })
}

/// One page of the account's reposts: list the repost records and
/// hydrate their subject posts.
async fn fetch_reposts_page(
    agent: &ViewerAgent,
    actor: AtIdentifier,
    cursor: Option<String>,
) -> Result<TimelinePage, AppError> {
    let collection = Nsid::new("app.bsky.feed.repost".into())
        .map_err(|error| AppError::Timeline(error.to_string()))?;
    let params = list_records::ParametersData {
        collection,
        cursor,
        limit: None,
        repo: actor,
        reverse: None,
    };
    let output = agent
        .list_records(params.into())
        .await
        .map_err(AppError::Timeline)?;
    let uris: Vec<String> = output
        .records
        .into_iter()
        .filter_map(|record| {
            let Object { data: record, .. } = record;
            let value = serde_json::to_value(record.value).ok()?;
            value
                .get("subject")
                .and_then(|subject| subject.get("uri"))
                .and_then(|uri| uri.as_str())
                .map(str::to_string)
        })
        .collect();
    let mut posts = Vec::new();
    for chunk in uris.chunks(25) {
        match fetch_posts(agent, chunk.to_vec()).await {
            Ok(mut page) => posts.append(&mut page),
            Err(error) => eprintln!("failed to hydrate reposts: {error}"),
        }
    }
    Ok(TimelinePage {
        posts,
        cursor: output.cursor,
    })
}

/// Load the signed-in account's user lists (excluding moderation lists).
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when there is no session or the request fails.
pub async fn fetch_saved_lists(agent: &ViewerAgent) -> Result<Vec<SavedListSummary>, AppError> {
    let did = agent
        .did()
        .await
        .ok_or_else(|| AppError::Timeline("no active session".into()))?;
    let params = get_lists::ParametersData {
        actor: AtIdentifier::from(did),
        cursor: None,
        limit: None,
        purposes: None,
    };
    let output = agent
        .get_lists(params.into())
        .await
        .map_err(AppError::Timeline)?;
    Ok(output
        .lists
        .into_iter()
        .filter_map(|list| {
            let Object { data, .. } = list;
            if data.purpose == "app.bsky.graph.defs#modlist" {
                return None;
            }
            Some(SavedListSummary {
                uri: data.uri,
                name: data.name,
                avatar: data.avatar.filter(|url| is_http_url(url)),
                description: data
                    .description
                    .map(|value| value.trim().to_string())
                    .filter(|value| !value.is_empty()),
                creator_handle: Some(data.creator.data.handle.as_str().to_string()),
            })
        })
        .collect())
}

/// Hydrate posts by AT-URI for live timeline updates.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the `getPosts` request fails.
pub async fn fetch_posts(
    agent: &ViewerAgent,
    uris: Vec<String>,
) -> Result<Vec<TimelinePost>, AppError> {
    if uris.is_empty() {
        return Ok(Vec::new());
    }
    let params = get_posts::ParametersData { uris };
    let output = agent
        .get_posts(params.into())
        .await
        .map_err(AppError::Timeline)?;
    Ok(output.posts.into_iter().filter_map(map_post_view).collect())
}
