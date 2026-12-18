use std::collections::{HashMap, HashSet};

use atrium_api::app::bsky::actor::defs::{
    PreferencesItem, SavedFeed, SavedFeedData, SavedFeedsPrefV2Data,
};
use atrium_api::app::bsky::actor::{get_preferences, put_preferences};
use atrium_api::app::bsky::bookmark::get_bookmarks;
use atrium_api::app::bsky::feed::defs::FeedViewPost;
use atrium_api::app::bsky::feed::{
    get_actor_likes, get_feed, get_feed_generators, get_list_feed, get_post_versions, get_posts,
    get_suggested_feeds, get_timeline, search_posts_v2,
};
use atrium_api::app::bsky::graph::get_lists;
use atrium_api::app::bsky::unspecced::get_popular_feed_generators;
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

/// Fetch every indexed version of a post, newest first.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the URI is invalid or the request fails.
pub async fn fetch_post_versions(
    agent: &ViewerAgent,
    post_uri: &str,
) -> Result<Vec<TimelinePost>, AppError> {
    let uri = post_uri.trim();
    if !uri.starts_with("at://") || uri.len() > 2048 {
        return Err(AppError::Timeline("invalid post URI".into()));
    }
    let params = get_post_versions::ParametersData {
        uri: uri.to_string(),
    };
    let output = agent
        .get_post_versions(params.into())
        .await
        .map_err(AppError::Timeline)?;
    Ok(output
        .versions
        .into_iter()
        .filter_map(map_post_view)
        .collect())
}

/// Fetch one page of the requested feed using the active viewer agent.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the `AppView` request fails.
#[expect(
    clippy::too_many_lines,
    reason = "Timeline mapping keeps all feed variants in one exhaustive match"
)]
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
            let actor = if let Some(actor) = actor
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
            {
                actor
            } else {
                let did = agent
                    .did()
                    .await
                    .ok_or_else(|| AppError::Timeline("no active session".into()))?;
                let did_ref: &str = did.as_ref();
                did_ref.to_string()
            };
            fetch_author_feed(agent, &actor, cursor, Some("posts_with_media")).await
        }
        TimelineFeed::Video { actor } => {
            let actor = actor
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty());
            if let Some(actor) = actor {
                fetch_author_feed(agent, &actor, cursor, Some("posts_with_video_only")).await
            } else {
                let page = fetch_generator_page(agent, DISCOVER_FEED_URI, cursor).await?;
                Ok(TimelinePage {
                    posts: page.posts.into_iter().filter(post_has_video).collect(),
                    cursor: page.cursor,
                })
            }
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

fn post_has_video(post: &TimelinePost) -> bool {
    match post.embed.as_ref() {
        Some(PostEmbed::Video { .. }) => true,
        Some(PostEmbed::RecordWithMedia { media, .. }) => {
            matches!(media.as_ref(), PostEmbed::Video { .. })
        }
        _ => false,
    }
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
#[derive(Default)]
struct FeedMeta {
    title: String,
    avatar: Option<String>,
    description: Option<String>,
    creator_handle: Option<String>,
}

pub async fn fetch_saved_feeds(agent: &ViewerAgent) -> Result<Vec<SavedFeedSummary>, AppError> {
    let preferences = agent
        .get_preferences(get_preferences::ParametersData {}.into())
        .await
        .map_err(AppError::Timeline)?;

    let mut entries: Vec<(String, String, bool)> = Vec::new();
    let mut seen = HashSet::new();
    let mut legacy_counter = 0usize;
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
                        entries.push((item.value, item.id, item.pinned));
                    }
                }
            }
            Union::Refs(PreferencesItem::SavedFeedsPref(pref)) => {
                let Object {
                    data: pref_data, ..
                } = *pref;
                for (pinned, uris) in [(true, pref_data.pinned), (false, pref_data.saved)] {
                    for uri in uris {
                        if uri.starts_with("at://")
                            && uri != DISCOVER_FEED_URI
                            && seen.insert(uri.clone())
                        {
                            legacy_counter += 1;
                            entries.push((uri, format!("legacy-{legacy_counter}"), pinned));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let uris: Vec<String> = entries.iter().map(|(uri, _, _)| uri.clone()).collect();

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

    Ok(entries
        .into_iter()
        .map(|(uri, id, pinned)| {
            // Leave unresolved names empty instead of leaking raw AT-URIs; the
            // client falls back to a localized "Custom feed" label.
            let meta = metas.remove(&uri).unwrap_or_default();
            SavedFeedSummary {
                id,
                uri,
                title: meta.title,
                pinned,
                avatar: meta.avatar,
                description: meta.description,
                creator_handle: meta.creator_handle,
            }
        })
        .collect())
}

fn map_generator_view(
    view: atrium_api::app::bsky::feed::defs::GeneratorView,
) -> Option<ExploreFeedSummary> {
    let Object { data: view, .. } = view;
    let title = view.display_name.trim().to_string();
    if title.is_empty() || !view.uri.starts_with("at://") {
        return None;
    }
    let Object { data: creator, .. } = view.creator;
    Some(ExploreFeedSummary {
        uri: view.uri,
        title,
        description: view
            .description
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty()),
        avatar: view.avatar.filter(|url| is_http_url(url)),
        creator_handle: Some(creator.handle.as_str().to_string()),
    })
}

/// Load suggested and popular feed generators for Explore.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when both discovery requests fail.
pub async fn fetch_explore_feeds(agent: &ViewerAgent) -> Result<Vec<ExploreFeedSummary>, AppError> {
    let mut feeds: Vec<ExploreFeedSummary> = Vec::new();
    let mut seen = HashSet::new();
    let mut last_error: Option<String> = None;

    let suggested = agent
        .get_suggested_feeds(
            get_suggested_feeds::ParametersData {
                cursor: None,
                limit: None,
            }
            .into(),
        )
        .await;
    match suggested {
        Ok(output) => {
            for view in output.feeds {
                if let Some(summary) = map_generator_view(view)
                    && seen.insert(summary.uri.clone())
                {
                    feeds.push(summary);
                }
            }
        }
        Err(error) => last_error = Some(error),
    }

    let popular = agent
        .get_popular_feed_generators(
            get_popular_feed_generators::ParametersData {
                cursor: None,
                limit: None,
                query: None,
            }
            .into(),
        )
        .await;
    match popular {
        Ok(output) => {
            for view in output.feeds.into_iter().take(12) {
                if let Some(summary) = map_generator_view(view)
                    && seen.insert(summary.uri.clone())
                {
                    feeds.push(summary);
                }
            }
        }
        Err(error) => {
            if feeds.is_empty() {
                last_error = Some(error);
            }
        }
    }

    if feeds.is_empty()
        && let Some(error) = last_error
    {
        return Err(AppError::Timeline(error));
    }
    feeds.truncate(16);
    Ok(feeds)
}

fn generate_saved_feed_id(offset: u64) -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    const ALPHABET: &[u8; 32] = b"234567abcdefghijklmnopqrstuvwxyz";
    let micros = u64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or_default(|duration| duration.as_micros()),
    )
    .unwrap_or(u64::MAX);
    let mut value = ((micros.wrapping_add(offset)) << 10) & 0x7FFF_FFFF_FFFF_FC00;
    let mut out = [0u8; 13];
    for index in (0..13).rev() {
        out[index] = ALPHABET[usize::try_from(value & 31).unwrap_or(0)];
        value >>= 5;
    }
    String::from_utf8_lossy(&out).to_string()
}

/// Persist the order and pinned state of saved feeds via `putPreferences`.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when a feed URI is invalid or the request fails.
pub async fn update_saved_feeds(
    agent: &ViewerAgent,
    items: Vec<SavedFeedPreferenceInput>,
) -> Result<Vec<SavedFeedSummary>, AppError> {
    let preferences = agent
        .get_preferences(get_preferences::ParametersData {}.into())
        .await
        .map_err(AppError::Timeline)?;

    let mut desired: Vec<SavedFeed> = Vec::new();
    let mut desired_values = HashSet::new();
    for (index, item) in items.into_iter().enumerate() {
        let value = item.value.trim().to_string();
        validate_feed_uri(&value)?;
        if value == DISCOVER_FEED_URI || !desired_values.insert(value.clone()) {
            continue;
        }
        let id = if item.id.trim().is_empty() || item.id.starts_with("legacy-") {
            generate_saved_feed_id(u64::try_from(index).unwrap_or(u64::MAX))
        } else {
            item.id.trim().to_string()
        };
        desired.push(
            SavedFeedData {
                id,
                pinned: item.pinned,
                r#type: "feed".to_string(),
                value,
            }
            .into(),
        );
    }

    let mut preserved: Vec<(usize, SavedFeed)> = Vec::new();
    let mut other_preferences = Vec::new();
    let mut existing_index = 0usize;
    for preference in preferences.preferences {
        match preference {
            Union::Refs(PreferencesItem::SavedFeedsPrefV2(pref)) => {
                let Object {
                    data: pref_data, ..
                } = *pref;
                for item in pref_data.items {
                    let Object { data: item, .. } = item;
                    let index = existing_index;
                    existing_index += 1;
                    if item.r#type != "feed" || !desired_values.contains(&item.value) {
                        preserved.push((
                            index,
                            SavedFeedData {
                                id: item.id,
                                pinned: item.pinned,
                                r#type: item.r#type,
                                value: item.value,
                            }
                            .into(),
                        ));
                    }
                }
            }
            other => other_preferences.push(other),
        }
    }

    let mut combined = desired;
    for (index, item) in preserved {
        let at = index.min(combined.len());
        combined.insert(at, item);
    }
    let pref: atrium_api::app::bsky::actor::defs::SavedFeedsPrefV2 =
        SavedFeedsPrefV2Data { items: combined }.into();
    other_preferences.push(Union::Refs(PreferencesItem::SavedFeedsPrefV2(Box::new(
        pref,
    ))));
    agent
        .put_preferences(
            put_preferences::InputData {
                preferences: other_preferences,
            }
            .into(),
        )
        .await
        .map_err(AppError::Timeline)?;

    fetch_saved_feeds(agent).await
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
