use std::collections::{HashMap, HashSet};

use atrium_api::app::bsky::actor::defs::{PreferencesItem, ProfileViewBasic};
use atrium_api::app::bsky::actor::get_preferences;
use atrium_api::app::bsky::bookmark::defs::{BookmarkView, BookmarkViewItemRefs};
use atrium_api::app::bsky::bookmark::get_bookmarks;
use atrium_api::app::bsky::embed::external::{
    View as ExternalView, ViewDataRefs as ExternalViewDataRefs,
};
use atrium_api::app::bsky::embed::gallery::{View as GalleryView, ViewItemsItem};
use atrium_api::app::bsky::embed::images::View as ImagesView;
use atrium_api::app::bsky::embed::record::{
    View as RecordView, ViewRecordEmbedsItem, ViewRecordRefs,
};
use atrium_api::app::bsky::embed::record_with_media::ViewMediaRefs;
use atrium_api::app::bsky::embed::video::View as VideoView;
use atrium_api::app::bsky::feed::defs::{
    FeedViewPost, FeedViewPostReasonRefs, PostView, PostViewEmbedRefs,
};
use atrium_api::app::bsky::feed::post;
use atrium_api::app::bsky::feed::{
    get_actor_likes, get_feed, get_feed_generators, get_list_feed, get_posts, get_timeline,
    search_posts_v2,
};
use atrium_api::app::bsky::graph::get_lists;
use atrium_api::app::bsky::richtext::facet;
use atrium_api::app::bsky::richtext::facet::MainFeaturesItem;
use atrium_api::com::atproto::repo::{list_records, strong_ref};
use atrium_api::types::string::{AtIdentifier, Nsid};
use atrium_api::types::{Object, TryFromUnknown, Union};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::atproto::social::{fetch_author_feed, parse_actor};
use crate::atproto::viewer::ViewerAgent;
use crate::error::AppError;

/// Bluesky's curated Discover feed.
const DISCOVER_FEED_URI: &str =
    "at://did:plc:z72i7hdynmk6r22z27h6tvur/app.bsky.feed.generator/whats-hot";

/// Which timeline feed to fetch.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TimelineFeed {
    Following,
    Discover,
    Bookmarks,
    Likes {
        #[serde(default)]
        actor: Option<String>,
    },
    Media {
        #[serde(default)]
        actor: Option<String>,
    },
    Replies {
        #[serde(default)]
        actor: Option<String>,
    },
    Reposts {
        #[serde(default)]
        actor: Option<String>,
    },
    Feed {
        uri: String,
    },
    Author {
        actor: String,
    },
    List {
        uri: String,
    },
}

/// One saved custom feed offered in the deck's add-column picker.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedFeedSummary {
    pub uri: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_handle: Option<String>,
}

/// One of the signed-in account's user lists offered in the column picker.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedListSummary {
    pub uri: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_handle: Option<String>,
}

/// One page of the authenticated home timeline.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelinePage {
    pub posts: Vec<TimelinePost>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

/// A timeline post flattened for the frontend.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
// Flat wire shape consumed by the Svelte client; flags stay separate booleans.
#[allow(clippy::struct_excessive_bools)]
pub struct TimelinePost {
    pub id: String,
    pub cid: String,
    pub author: PostAuthor,
    pub created_at: String,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facets: Option<Vec<PostFacet>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embed: Option<PostEmbed>,
    pub stats: PostStats,
    pub liked: bool,
    pub reposted: bool,
    pub bookmarked: bool,
    pub is_reply: bool,
    pub is_repost: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub like_uri: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repost_uri: Option<String>,
}

/// Author fields shown on a timeline post.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PostAuthor {
    pub did: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    pub handle: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
}

/// Engagement counts for a post.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PostStats {
    pub replies: i64,
    pub reposts: i64,
    pub likes: i64,
}

/// Supported post embeds. Unsupported embed types are omitted.
#[derive(Clone, Debug, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum PostEmbed {
    External {
        uri: String,
        title: String,
        description: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        source: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        reading_time_minutes: Option<i64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        thumb: Option<String>,
        article: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        standard_site: Option<StandardSiteInfo>,
    },
    Images {
        images: Vec<PostImage>,
    },
    Video {
        playlist: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        thumbnail: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        alt: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        width: Option<u64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        height: Option<u64>,
    },
    Record {
        #[serde(skip_serializing_if = "Option::is_none")]
        record: Option<QuotedPost>,
        #[serde(skip_serializing_if = "Option::is_none")]
        unavailable: Option<QuoteUnavailable>,
    },
    RecordWithMedia {
        #[serde(skip_serializing_if = "Option::is_none")]
        record: Option<QuotedPost>,
        #[serde(skip_serializing_if = "Option::is_none")]
        unavailable: Option<QuoteUnavailable>,
        media: Box<PostEmbed>,
    },
}

/// A rich-text annotation using UTF-16 offsets for the frontend.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PostFacet {
    pub start: usize,
    pub end: usize,
    #[serde(flatten)]
    pub feature: PostFacetFeature,
}

/// What a rich-text annotation points at.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PostFacetFeature {
    Link { uri: String },
    Mention { did: String },
    Tag { tag: String },
}

/// Quoted post preview shown inside a record embed.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotedPost {
    pub uri: String,
    pub author: PostAuthor,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facets: Option<Vec<PostFacet>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media: Option<Box<PostEmbed>>,
}

/// Why a quoted record cannot be shown.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum QuoteUnavailable {
    Blocked,
    Detached,
    NotFound,
    Unsupported,
}

/// Which Standard.site subject an external embed points at.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum StandardSiteKind {
    Document,
    Publication,
}

/// Standard.site viewer state attached to an external embed.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StandardSiteInfo {
    pub kind: StandardSiteKind,
    pub subject_uri: String,
    pub count: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reaction_uri: Option<String>,
}

/// One image inside an images embed.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PostImage {
    pub url: String,
    pub alt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u64>,
}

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

fn map_bookmark_view(bookmark: BookmarkView) -> Option<TimelinePost> {
    let Object { data: bookmark, .. } = bookmark;
    match bookmark.item {
        Union::Refs(BookmarkViewItemRefs::AppBskyFeedDefsPostView(view)) => map_post_view(*view)
            .map(|mut post| {
                post.bookmarked = true;
                post
            }),
        _ => None,
    }
}

fn map_feed_post(item: FeedViewPost) -> Option<TimelinePost> {
    let Object {
        data: feed_item, ..
    } = item;
    let is_repost = matches!(
        feed_item.reason,
        Some(Union::Refs(FeedViewPostReasonRefs::ReasonRepost(_)))
    );
    let is_reply = feed_item.reply.is_some();
    let mut post = map_post_view(feed_item.post)?;
    post.is_reply = post.is_reply || is_reply;
    post.is_repost = is_repost;
    Some(post)
}

/// Reads the optional client name a post was published with.
fn extract_via(record: &atrium_api::types::Unknown) -> Option<String> {
    let value = serde_json::to_value(record).ok()?;
    let via = value.get("via")?.as_str()?.trim();
    (!via.is_empty()).then(|| via.to_owned())
}

pub(crate) fn map_post_view(post_view: PostView) -> Option<TimelinePost> {
    let Object { data: post, .. } = post_view;

    let via = extract_via(&post.record);
    let record = match post::RecordData::try_from_unknown(post.record) {
        Ok(record) => record,
        Err(error) => {
            eprintln!("skipping timeline post {}: {error}", post.uri);
            return None;
        }
    };

    let created_at = record.created_at.as_str().to_string();
    let is_reply = record.reply.is_some();
    let facets = map_facets(&record.text, record.facets);
    let text = record.text;

    let (liked, reposted, bookmarked, like_uri, repost_uri) = match post.viewer {
        Some(viewer) => {
            let Object { data: viewer, .. } = viewer;
            let liked = viewer.like.is_some();
            let reposted = viewer.repost.is_some();
            let bookmarked = viewer.bookmarked.unwrap_or(false);
            (liked, reposted, bookmarked, viewer.like, viewer.repost)
        }
        None => (false, false, false, None, None),
    };

    let Object { data: author, .. } = post.author;
    let stats = PostStats {
        replies: post.reply_count.unwrap_or(0),
        reposts: post.repost_count.unwrap_or(0),
        likes: post.like_count.unwrap_or(0),
    };
    let embed = map_embed(post.embed);

    Some(TimelinePost {
        id: post.uri,
        cid: post.cid.as_ref().to_string(),
        author: PostAuthor {
            did: author.did.into(),
            display_name: author.display_name,
            handle: author.handle.into(),
            avatar: author.avatar,
        },
        created_at,
        text,
        via,
        facets,
        embed,
        stats,
        liked,
        reposted,
        bookmarked,
        is_reply,
        is_repost: false,
        like_uri,
        repost_uri,
    })
}

fn map_embed(embed: Option<Union<PostViewEmbedRefs>>) -> Option<PostEmbed> {
    let Some(Union::Refs(refs)) = embed else {
        return None;
    };

    match refs {
        PostViewEmbedRefs::AppBskyEmbedExternalView(view) => map_external_view(*view),
        PostViewEmbedRefs::AppBskyEmbedImagesView(view) => map_images_view(*view),
        PostViewEmbedRefs::AppBskyEmbedVideoView(view) => map_video_view(*view),
        PostViewEmbedRefs::AppBskyEmbedGalleryView(view) => map_gallery_view(*view),
        PostViewEmbedRefs::AppBskyEmbedRecordView(view) => Some(map_record_embed(*view)),
        PostViewEmbedRefs::AppBskyEmbedRecordWithMediaView(view) => {
            map_record_with_media_view(*view)
        }
    }
}

fn map_media_union(media: Union<ViewMediaRefs>) -> Option<PostEmbed> {
    let Union::Refs(refs) = media else {
        return None;
    };
    match refs {
        ViewMediaRefs::AppBskyEmbedImagesView(view) => map_images_view(*view),
        ViewMediaRefs::AppBskyEmbedVideoView(view) => map_video_view(*view),
        ViewMediaRefs::AppBskyEmbedGalleryView(view) => map_gallery_view(*view),
        ViewMediaRefs::AppBskyEmbedExternalView(view) => map_external_view(*view),
    }
}

fn uri_collection(uri: &str) -> Option<&str> {
    let rest = uri.strip_prefix("at://")?;
    let mut parts = rest.split('/');
    parts.next()?;
    parts.next()
}

fn standard_site_subject_uri(
    references: Option<Vec<strong_ref::Main>>,
    collection: &str,
) -> Option<String> {
    references?.into_iter().find_map(|reference| {
        let Object {
            data: reference, ..
        } = reference;
        (uri_collection(&reference.uri) == Some(collection)).then_some(reference.uri)
    })
}

fn map_standard_site(
    kind: StandardSiteKind,
    references: Option<Vec<strong_ref::Main>>,
    count: Option<usize>,
    reaction_uri: Option<String>,
) -> Option<StandardSiteInfo> {
    let collection = match kind {
        StandardSiteKind::Document => "site.standard.document",
        StandardSiteKind::Publication => "site.standard.publication",
    };
    let subject_uri = standard_site_subject_uri(references, collection)?;
    Some(StandardSiteInfo {
        kind,
        subject_uri,
        count: i64::try_from(count.unwrap_or(0)).unwrap_or(i64::MAX),
        reaction_uri,
    })
}

fn map_external_view(view: ExternalView) -> Option<PostEmbed> {
    let Object { data: view, .. } = view;
    let Object { data: external, .. } = view.external;
    if !is_http_url(&external.uri) {
        return None;
    }

    let reading_time = external.reading_time;
    let thumb = external.thumb.filter(|url| is_http_url(url));
    let source = external.source.map(|source| {
        let Object { data: source, .. } = source;
        source.title
    });

    let (article, standard_site, data_reading_time, data_thumb) = match view.data {
        Some(Union::Refs(ExternalViewDataRefs::ViewArticle(article))) => {
            let Object { data: article, .. } = *article;
            let reaction_uri = article.viewer.and_then(|viewer| {
                let Object { data: viewer, .. } = viewer;
                viewer.like
            });
            let standard_site = map_standard_site(
                StandardSiteKind::Document,
                article.associated_refs,
                article.like_count,
                reaction_uri,
            );
            let reading_time = article
                .reading_time
                .and_then(|minutes| i64::try_from(minutes.get()).ok());
            let image = article.image.filter(|url| is_http_url(url));
            (true, standard_site, reading_time, image)
        }
        Some(Union::Refs(ExternalViewDataRefs::ViewArticlePublication(publication))) => {
            let Object {
                data: publication, ..
            } = *publication;
            let reaction_uri = publication.viewer.and_then(|viewer| {
                let Object { data: viewer, .. } = viewer;
                viewer.subscription
            });
            let standard_site = map_standard_site(
                StandardSiteKind::Publication,
                publication.associated_refs,
                publication.subscription_count,
                reaction_uri,
            );
            let image = publication.image.filter(|url| is_http_url(url));
            let logo = publication.logo.filter(|url| is_http_url(url));
            (false, standard_site, None, image.or(logo))
        }
        _ => (false, None, None, None),
    };

    Some(PostEmbed::External {
        uri: external.uri,
        title: external.title,
        description: external.description,
        source,
        reading_time_minutes: data_reading_time.or(reading_time),
        thumb: thumb.or(data_thumb),
        article,
        standard_site,
    })
}

fn map_image(image: atrium_api::app::bsky::embed::images::ViewImage) -> Option<PostImage> {
    let Object { data: image, .. } = image;
    if !is_http_url(&image.fullsize) {
        return None;
    }
    let width = image.aspect_ratio.as_ref().map(|ratio| ratio.width.get());
    let height = image.aspect_ratio.as_ref().map(|ratio| ratio.height.get());
    Some(PostImage {
        url: image.fullsize,
        alt: image.alt,
        width,
        height,
    })
}

fn map_images_view(view: ImagesView) -> Option<PostEmbed> {
    let Object { data: view, .. } = view;
    let images = view
        .images
        .into_iter()
        .filter_map(map_image)
        .collect::<Vec<_>>();
    (!images.is_empty()).then_some(PostEmbed::Images { images })
}

fn map_gallery_view(view: GalleryView) -> Option<PostEmbed> {
    let Object { data: view, .. } = view;
    let images = view
        .items
        .into_iter()
        .filter_map(|item| {
            let Union::Refs(ViewItemsItem::ViewImage(image)) = item else {
                return None;
            };
            let Object { data: image, .. } = *image;
            if !is_http_url(&image.fullsize) {
                return None;
            }
            Some(PostImage {
                url: image.fullsize,
                alt: image.alt,
                width: Some(image.aspect_ratio.width.get()),
                height: Some(image.aspect_ratio.height.get()),
            })
        })
        .collect::<Vec<_>>();
    (!images.is_empty()).then_some(PostEmbed::Images { images })
}

fn map_video_view(view: VideoView) -> Option<PostEmbed> {
    let Object { data: view, .. } = view;
    if !is_http_url(&view.playlist) {
        return None;
    }
    let width = view.aspect_ratio.as_ref().map(|ratio| ratio.width.get());
    let height = view.aspect_ratio.as_ref().map(|ratio| ratio.height.get());
    Some(PostEmbed::Video {
        playlist: view.playlist,
        thumbnail: view.thumbnail.filter(|url| is_http_url(url)),
        alt: view.alt,
        width,
        height,
    })
}

fn map_record_author(author: ProfileViewBasic) -> PostAuthor {
    let Object { data: author, .. } = author;
    PostAuthor {
        did: author.did.into(),
        display_name: author.display_name,
        handle: author.handle.into(),
        avatar: author.avatar.filter(|url| is_http_url(url)),
    }
}

/// Counts UTF-16 code units before `byte_offset` in UTF-8 `text`.
fn utf16_offset(text: &str, byte_offset: usize) -> usize {
    let mut bytes = 0;
    let mut units = 0;
    for ch in text.chars() {
        if bytes >= byte_offset {
            break;
        }
        bytes += ch.len_utf8();
        units += ch.len_utf16();
    }
    units
}

/// Converts AT Protocol byte-offset facets into UTF-16 offset facets.
fn map_facets(text: &str, facets: Option<Vec<facet::Main>>) -> Option<Vec<PostFacet>> {
    let facets = facets?;
    let mapped: Vec<PostFacet> = facets
        .into_iter()
        .filter_map(|facet| {
            let Object { data, .. } = facet;
            let start = utf16_offset(text, data.index.byte_start);
            let end = utf16_offset(text, data.index.byte_end);
            if end <= start {
                return None;
            }
            let feature = data.features.into_iter().find_map(|feature| {
                let Union::Refs(feature) = feature else {
                    return None;
                };
                match feature {
                    MainFeaturesItem::Link(link) => {
                        let uri = link.uri.clone();
                        (uri.starts_with("https://") || uri.starts_with("http://"))
                            .then_some(PostFacetFeature::Link { uri })
                    }
                    MainFeaturesItem::Mention(mention) => {
                        let did = mention.did.as_str().trim().to_owned();
                        (!did.is_empty()).then_some(PostFacetFeature::Mention { did })
                    }
                    MainFeaturesItem::Tag(tag) => {
                        let tag = tag.tag.trim().to_owned();
                        (!tag.is_empty()).then_some(PostFacetFeature::Tag { tag })
                    }
                }
            })?;
            Some(PostFacet {
                start,
                end,
                feature,
            })
        })
        .collect();
    (!mapped.is_empty()).then_some(mapped)
}

fn map_quoted_media(embed: Union<ViewRecordEmbedsItem>) -> Option<PostEmbed> {
    let Union::Refs(refs) = embed else {
        return None;
    };
    match refs {
        ViewRecordEmbedsItem::AppBskyEmbedImagesView(view) => map_images_view(*view),
        ViewRecordEmbedsItem::AppBskyEmbedVideoView(view) => map_video_view(*view),
        ViewRecordEmbedsItem::AppBskyEmbedGalleryView(view) => map_gallery_view(*view),
        ViewRecordEmbedsItem::AppBskyEmbedExternalView(view) => map_external_view(*view),
        ViewRecordEmbedsItem::AppBskyEmbedRecordWithMediaView(view) => {
            let Object { data: view, .. } = *view;
            map_media_union(view.media)
        }
        ViewRecordEmbedsItem::AppBskyEmbedRecordView(_) => None,
    }
}

fn map_record_view(view: RecordView) -> (Option<QuotedPost>, Option<QuoteUnavailable>) {
    let Object { data: view, .. } = view;
    let Union::Refs(refs) = view.record else {
        return (None, Some(QuoteUnavailable::Unsupported));
    };
    match refs {
        ViewRecordRefs::ViewRecord(record) => {
            let Object { data: record, .. } = *record;
            let Ok(post_record) = post::RecordData::try_from_unknown(record.value) else {
                return (None, Some(QuoteUnavailable::Unsupported));
            };
            let media = record
                .embeds
                .and_then(|embeds| embeds.into_iter().find_map(map_quoted_media));
            let facets = map_facets(&post_record.text, post_record.facets);
            (
                Some(QuotedPost {
                    uri: record.uri,
                    author: map_record_author(record.author),
                    text: post_record.text,
                    facets,
                    created_at: Some(post_record.created_at.as_str().to_string()),
                    media: media.map(Box::new),
                }),
                None,
            )
        }
        ViewRecordRefs::ViewBlocked(_) => (None, Some(QuoteUnavailable::Blocked)),
        ViewRecordRefs::ViewDetached(_) => (None, Some(QuoteUnavailable::Detached)),
        ViewRecordRefs::ViewNotFound(_) => (None, Some(QuoteUnavailable::NotFound)),
        _ => (None, Some(QuoteUnavailable::Unsupported)),
    }
}

fn map_record_embed(view: RecordView) -> PostEmbed {
    let (record, unavailable) = map_record_view(view);
    PostEmbed::Record {
        record,
        unavailable,
    }
}

fn map_record_with_media_view(
    view: atrium_api::app::bsky::embed::record_with_media::View,
) -> Option<PostEmbed> {
    let Object { data: view, .. } = view;
    let (record, unavailable) = map_record_view(view.record);
    let media = map_media_union(view.media);
    match media {
        Some(media) if record.is_some() || unavailable.is_some() => {
            Some(PostEmbed::RecordWithMedia {
                record,
                unavailable,
                media: Box::new(media),
            })
        }
        Some(media) => Some(media),
        None if record.is_some() || unavailable.is_some() => Some(PostEmbed::Record {
            record,
            unavailable,
        }),
        None => None,
    }
}

pub(crate) fn is_http_url(uri: &str) -> bool {
    Url::parse(uri).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed_from(json: serde_json::Value) -> get_timeline::OutputData {
        serde_json::from_value(json).unwrap()
    }

    #[test]
    fn deserializes_feed_names() {
        assert_eq!(
            serde_json::from_str::<TimelineFeed>(r#"{"kind":"following"}"#).unwrap(),
            TimelineFeed::Following
        );
        assert_eq!(
            serde_json::from_str::<TimelineFeed>(r#"{"kind":"discover"}"#).unwrap(),
            TimelineFeed::Discover
        );
        assert_eq!(
            serde_json::from_str::<TimelineFeed>(r#"{"kind":"bookmarks"}"#).unwrap(),
            TimelineFeed::Bookmarks
        );
        assert_eq!(
            serde_json::from_str::<TimelineFeed>(
                r#"{"kind":"feed","uri":"at://did:plc:x/app.bsky.feed.generator/y"}"#
            )
            .unwrap(),
            TimelineFeed::Feed {
                uri: "at://did:plc:x/app.bsky.feed.generator/y".into()
            }
        );
        for (json, expected) in [
            (r#"{"kind":"likes"}"#, TimelineFeed::Likes { actor: None }),
            (r#"{"kind":"media"}"#, TimelineFeed::Media { actor: None }),
            (
                r#"{"kind":"replies"}"#,
                TimelineFeed::Replies { actor: None },
            ),
            (
                r#"{"kind":"reposts"}"#,
                TimelineFeed::Reposts { actor: None },
            ),
            (
                r#"{"kind":"likes","actor":"alice.test"}"#,
                TimelineFeed::Likes {
                    actor: Some("alice.test".into()),
                },
            ),
            (
                r#"{"kind":"replies","actor":"did:plc:alice"}"#,
                TimelineFeed::Replies {
                    actor: Some("did:plc:alice".into()),
                },
            ),
            (
                r#"{"kind":"author","actor":"did:plc:alice"}"#,
                TimelineFeed::Author {
                    actor: "did:plc:alice".into(),
                },
            ),
            (
                r#"{"kind":"list","uri":"at://did:plc:x/app.bsky.graph.list/y"}"#,
                TimelineFeed::List {
                    uri: "at://did:plc:x/app.bsky.graph.list/y".into(),
                },
            ),
        ] {
            assert_eq!(
                serde_json::from_str::<TimelineFeed>(json).unwrap(),
                expected
            );
        }
    }

    #[test]
    fn validates_custom_feed_uris() {
        assert!(validate_feed_uri("at://did:plc:x/app.bsky.feed.generator/y").is_ok());
        assert!(validate_feed_uri("https://example.com/feed").is_err());
        assert!(validate_feed_uri("at://bad feed").is_err());
    }

    #[test]
    fn maps_bookmark_post_views_and_skips_other_items() {
        let output: get_bookmarks::OutputData = serde_json::from_value(serde_json::json!({
            "cursor": "next",
            "bookmarks": [{
                "subject": {
                    "uri": "at://did:plc:alice/app.bsky.feed.post/1",
                    "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku"
                },
                "item": {
                    "$type": "app.bsky.feed.defs#postView",
                    "uri": "at://did:plc:alice/app.bsky.feed.post/1",
                    "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
                    "author": { "did": "did:plc:alice", "handle": "alice.test" },
                    "record": {
                        "$type": "app.bsky.feed.post",
                        "createdAt": "2026-01-01T00:00:00.000Z",
                        "text": "Saved"
                    },
                    "indexedAt": "2026-01-01T00:00:01.000Z"
                }
            }]
        }))
        .unwrap();
        let posts: Vec<_> = output
            .bookmarks
            .into_iter()
            .filter_map(map_bookmark_view)
            .collect();
        assert_eq!(posts.len(), 1);
        assert_eq!(posts[0].text, "Saved");
        assert!(posts[0].bookmarked);
    }

    #[test]
    fn maps_post_text_author_stats_and_viewer_state() {
        let output = feed_from(serde_json::json!({
            "cursor": "next-cursor",
            "feed": [{
                "post": {
                    "uri": "at://did:plc:alice/app.bsky.feed.post/1",
                    "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
                    "author": {
                        "did": "did:plc:alice",
                        "handle": "alice.test",
                        "displayName": "Alice",
                        "avatar": "https://example.com/avatar.png"
                    },
                    "record": {
                        "$type": "app.bsky.feed.post",
                        "createdAt": "2026-01-01T00:00:00.000Z",
                        "text": "Hello world"
                    },
                    "indexedAt": "2026-01-01T00:00:01.000Z",
                    "replyCount": 2,
                    "repostCount": 3,
                    "likeCount": 4,
                    "viewer": {
                        "like": "at://did:plc:me/app.bsky.feed.like/1",
                        "bookmarked": true
                    }
                }
            }]
        }));
        let get_timeline::OutputData { feed, cursor, .. } = output;
        let page = TimelinePage {
            posts: feed.into_iter().filter_map(map_feed_post).collect(),
            cursor,
        };

        assert_eq!(page.cursor.as_deref(), Some("next-cursor"));
        let post = &page.posts[0];
        assert_eq!(post.text, "Hello world");
        assert_eq!(post.author.display_name.as_deref(), Some("Alice"));
        assert_eq!(post.stats.likes, 4);
        assert!(post.liked);
        assert!(!post.reposted);
        assert!(post.bookmarked);
    }

    #[test]
    fn maps_reply_and_repost_flags() {
        let cid = "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku";
        let output = feed_from(serde_json::json!({
            "feed": [
                {
                    "post": {
                        "uri": "at://did:plc:alice/app.bsky.feed.post/1",
                        "cid": cid,
                        "author": { "did": "did:plc:alice", "handle": "alice.test" },
                        "record": {
                            "$type": "app.bsky.feed.post",
                            "createdAt": "2026-01-01T00:00:00.000Z",
                            "text": "Reply",
                            "reply": {
                                "root": {
                                    "uri": "at://did:plc:bob/app.bsky.feed.post/0",
                                    "cid": cid
                                },
                                "parent": {
                                    "uri": "at://did:plc:bob/app.bsky.feed.post/0",
                                    "cid": cid
                                }
                            }
                        },
                        "indexedAt": "2026-01-01T00:00:01.000Z"
                    }
                },
                {
                    "post": {
                        "uri": "at://did:plc:bob/app.bsky.feed.post/2",
                        "cid": cid,
                        "author": { "did": "did:plc:bob", "handle": "bob.test" },
                        "record": {
                            "$type": "app.bsky.feed.post",
                            "createdAt": "2026-01-01T00:00:00.000Z",
                            "text": "Boosted"
                        },
                        "indexedAt": "2026-01-01T00:00:01.000Z"
                    },
                    "reason": {
                        "$type": "app.bsky.feed.defs#reasonRepost",
                        "by": { "did": "did:plc:alice", "handle": "alice.test" },
                        "indexedAt": "2026-01-01T00:00:02.000Z"
                    }
                }
            ]
        }));
        let get_timeline::OutputData { feed, .. } = output;
        let posts: Vec<_> = feed.into_iter().filter_map(map_feed_post).collect();

        assert_eq!(posts.len(), 2);
        assert!(posts[0].is_reply);
        assert!(!posts[0].is_repost);
        assert!(!posts[1].is_reply);
        assert!(posts[1].is_repost);
    }

    #[test]
    fn maps_trimmed_via_client_name() {
        let map_via = |via: &str| {
            let output = feed_from(serde_json::json!({
                "feed": [{
                    "post": {
                        "uri": "at://did:plc:alice/app.bsky.feed.post/via",
                        "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
                        "author": { "did": "did:plc:alice", "handle": "alice.test" },
                        "record": {
                            "$type": "app.bsky.feed.post",
                            "createdAt": "2026-01-01T00:00:00.000Z",
                            "text": "Hello",
                            "via": via
                        },
                        "indexedAt": "2026-01-01T00:00:01.000Z"
                    }
                }]
            }));
            output
                .feed
                .into_iter()
                .next()
                .and_then(map_feed_post)
                .unwrap()
        };

        assert_eq!(map_via("  Urara  ").via.as_deref(), Some("Urara"));
        assert_eq!(map_via("   ").via, None);
    }

    fn feed_with_record(record: &serde_json::Value) -> Option<TimelinePost> {
        feed_from(serde_json::json!({
            "feed": [{
                "post": {
                    "uri": "at://did:plc:alice/app.bsky.feed.post/facets",
                    "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
                    "author": { "did": "did:plc:alice", "handle": "alice.test" },
                    "record": record,
                    "indexedAt": "2026-01-01T00:00:01.000Z"
                }
            }]
        }))
        .feed
        .into_iter()
        .next()
        .and_then(map_feed_post)
    }

    #[test]
    fn maps_facets_to_utf16_offsets() {
        let text = "こんにちは @alice #青空 https://example.com";
        let post = feed_with_record(&serde_json::json!({
            "$type": "app.bsky.feed.post",
            "createdAt": "2026-01-01T00:00:00.000Z",
            "text": text,
            "facets": [
                {
                    "index": { "byteStart": 16, "byteEnd": 22 },
                    "features": [{
                        "$type": "app.bsky.richtext.facet#mention",
                        "did": "did:plc:alice"
                    }]
                },
                {
                    "index": { "byteStart": 23, "byteEnd": 30 },
                    "features": [{
                        "$type": "app.bsky.richtext.facet#tag",
                        "tag": "青空"
                    }]
                },
                {
                    "index": { "byteStart": 31, "byteEnd": 50 },
                    "features": [{
                        "$type": "app.bsky.richtext.facet#link",
                        "uri": "https://example.com"
                    }]
                }
            ]
        }))
        .unwrap();
        assert_eq!(
            post.facets,
            Some(vec![
                PostFacet {
                    start: 6,
                    end: 12,
                    feature: PostFacetFeature::Mention {
                        did: "did:plc:alice".into()
                    }
                },
                PostFacet {
                    start: 13,
                    end: 16,
                    feature: PostFacetFeature::Tag {
                        tag: "青空".into()
                    }
                },
                PostFacet {
                    start: 17,
                    end: 36,
                    feature: PostFacetFeature::Link {
                        uri: "https://example.com".into()
                    }
                }
            ])
        );
    }

    #[test]
    fn rejects_invalid_facets() {
        let post = feed_with_record(&serde_json::json!({
            "$type": "app.bsky.feed.post",
            "createdAt": "2026-01-01T00:00:00.000Z",
            "text": "abc",
            "facets": [{
                "index": { "byteStart": 0, "byteEnd": 3 },
                "features": [{
                    "$type": "app.bsky.richtext.facet#link",
                    "uri": "javascript:alert(1)"
                }]
            }]
        }))
        .unwrap();
        assert_eq!(post.facets, None);
    }

    #[test]
    fn maps_external_article_embed() {
        let output = feed_from(serde_json::json!({
            "feed": [{
                "post": {
                    "uri": "at://did:plc:alice/app.bsky.feed.post/2",
                    "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
                    "author": {
                        "did": "did:plc:alice",
                        "handle": "alice.test"
                    },
                    "record": {
                        "$type": "app.bsky.feed.post",
                        "createdAt": "2026-01-01T00:00:00.000Z",
                        "text": "Read this"
                    },
                    "indexedAt": "2026-01-01T00:00:01.000Z",
                    "embed": {
                        "$type": "app.bsky.embed.external#view",
                        "external": {
                            "uri": "https://example.com/article",
                            "title": "An article",
                            "description": "Desc",
                            "thumb": "https://cdn.example/thumb.jpg",
                            "readingTime": 3,
                            "source": {
                                "uri": "https://pub.example",
                                "title": "Pub"
                            }
                        },
                        "data": {
                            "$type": "app.bsky.embed.external#viewArticle",
                            "uri": "https://pub.example/article",
                            "title": "An article",
                            "description": "Desc",
                            "readingTime": 3
                        }
                    }
                }
            }]
        }));
        let post = map_feed_post(output.feed.into_iter().next().unwrap()).unwrap();
        let Some(PostEmbed::External {
            uri,
            source,
            reading_time_minutes,
            thumb,
            article,
            ..
        }) = post.embed
        else {
            panic!("expected external embed");
        };
        assert_eq!(uri, "https://example.com/article");
        assert_eq!(source.as_deref(), Some("Pub"));
        assert_eq!(reading_time_minutes, Some(3));
        assert_eq!(thumb.as_deref(), Some("https://cdn.example/thumb.jpg"));
        assert!(article);
    }

    #[test]
    fn maps_standard_site_document_embed() {
        let output = feed_from(serde_json::json!({
            "feed": [
                {
                    "post": {
                        "uri": "at://did:plc:alice/app.bsky.feed.post/sd1",
                        "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
                        "author": { "did": "did:plc:alice", "handle": "alice.test" },
                        "record": {
                            "$type": "app.bsky.feed.post",
                            "createdAt": "2026-01-01T00:00:00.000Z",
                            "text": "Read this"
                        },
                        "indexedAt": "2026-01-01T00:00:01.000Z",
                        "embed": {
                            "$type": "app.bsky.embed.external#view",
                            "external": {
                                "uri": "https://blog.example.com/entry",
                                "title": "Longform Entry",
                                "description": "Details",
                                "thumb": "https://cdn.example/thumb.jpg"
                            },
                            "data": {
                                "$type": "app.bsky.embed.external#viewArticle",
                                "uri": "https://blog.example.com/entry",
                                "title": "Longform Entry",
                                "description": "Details",
                                "associatedRefs": [
                                    {
                                        "uri": "at://did:plc:abc/site.standard.publication/main",
                                        "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku"
                                    },
                                    {
                                        "uri": "at://did:plc:abc/site.standard.document/entry1",
                                        "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku"
                                    }
                                ],
                                "likeCount": 7,
                                "readingTime": 4,
                                "viewer": {
                                    "like": "at://did:plc:me/site.standard.graph.recommend/r1"
                                }
                            }
                        }
                    }
                }
            ]
        }));
        let first = output.feed.into_iter().find_map(map_feed_post).unwrap();
        let Some(PostEmbed::External {
            article,
            reading_time_minutes,
            standard_site: Some(document),
            ..
        }) = first.embed
        else {
            panic!("expected Standard.site document embed");
        };
        assert!(article);
        assert_eq!(reading_time_minutes, Some(4));
        assert!(matches!(document.kind, StandardSiteKind::Document));
        assert_eq!(
            document.subject_uri,
            "at://did:plc:abc/site.standard.document/entry1"
        );
        assert_eq!(document.count, 7);
        assert_eq!(
            document.reaction_uri.as_deref(),
            Some("at://did:plc:me/site.standard.graph.recommend/r1")
        );
    }

    #[test]
    fn maps_standard_site_publication_embed() {
        let output = feed_from(serde_json::json!({
            "feed": [{
                "post": {
                    "uri": "at://did:plc:alice/app.bsky.feed.post/sd2",
                    "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
                    "author": { "did": "did:plc:alice", "handle": "alice.test" },
                    "record": {
                        "$type": "app.bsky.feed.post",
                        "createdAt": "2026-01-01T00:00:00.000Z",
                        "text": "Subscribe"
                    },
                    "indexedAt": "2026-01-01T00:00:01.000Z",
                    "embed": {
                        "$type": "app.bsky.embed.external#view",
                        "external": {
                            "uri": "https://pub.example.com/",
                            "title": "My Publication",
                            "description": "Weekly essays"
                        },
                        "data": {
                            "$type": "app.bsky.embed.external#viewArticlePublication",
                            "uri": "https://pub.example.com/",
                            "title": "My Publication",
                            "description": "Weekly essays",
                            "associatedRefs": [{
                                "uri": "at://did:plc:abc/site.standard.publication/main",
                                "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku"
                            }],
                            "subscriptionCount": 12,
                            "viewer": {
                                "subscription": "at://did:plc:me/site.standard.graph.subscription/s1"
                            }
                        }
                    }
                }
            }]
        }));
        let post = output.feed.into_iter().find_map(map_feed_post).unwrap();
        let Some(PostEmbed::External {
            article,
            standard_site: Some(publication),
            ..
        }) = post.embed
        else {
            panic!("expected Standard.site publication embed");
        };
        assert!(!article);
        assert!(matches!(publication.kind, StandardSiteKind::Publication));
        assert_eq!(
            publication.subject_uri,
            "at://did:plc:abc/site.standard.publication/main"
        );
        assert_eq!(publication.count, 12);
        assert_eq!(
            publication.reaction_uri.as_deref(),
            Some("at://did:plc:me/site.standard.graph.subscription/s1")
        );
    }

    #[test]
    fn rejects_non_http_embed_urls() {
        let output = feed_from(serde_json::json!({
            "feed": [{
                "post": {
                    "uri": "at://did:plc:alice/app.bsky.feed.post/3",
                    "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
                    "author": { "did": "did:plc:alice", "handle": "alice.test" },
                    "record": {
                        "$type": "app.bsky.feed.post",
                        "createdAt": "2026-01-01T00:00:00.000Z",
                        "text": "Bad link"
                    },
                    "indexedAt": "2026-01-01T00:00:01.000Z",
                    "embed": {
                        "$type": "app.bsky.embed.external#view",
                        "external": {
                            "uri": "javascript:alert(1)",
                            "title": "Bad",
                            "description": "Bad"
                        }
                    }
                }
            }]
        }));
        let post = map_feed_post(output.feed.into_iter().next().unwrap()).unwrap();
        assert!(post.embed.is_none());
    }

    #[test]
    fn maps_images_embed_and_filters_non_http_urls() {
        let output = feed_from(serde_json::json!({
            "feed": [{
                "post": {
                    "uri": "at://did:plc:alice/app.bsky.feed.post/4",
                    "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
                    "author": { "did": "did:plc:alice", "handle": "alice.test" },
                    "record": {
                        "$type": "app.bsky.feed.post",
                        "createdAt": "2026-01-01T00:00:00.000Z",
                        "text": "Photos"
                    },
                    "indexedAt": "2026-01-01T00:00:01.000Z",
                    "embed": {
                        "$type": "app.bsky.embed.images#view",
                        "images": [
                            {
                                "thumb": "https://cdn.example/thumb.jpg",
                                "fullsize": "https://cdn.example/full.jpg",
                                "alt": "A photo",
                                "aspectRatio": { "width": 4, "height": 3 }
                            },
                            {
                                "thumb": "https://cdn.example/thumb2.jpg",
                                "fullsize": "javascript:alert(1)",
                                "alt": "Bad"
                            }
                        ]
                    }
                }
            }]
        }));
        let post = map_feed_post(output.feed.into_iter().next().unwrap()).unwrap();
        let Some(PostEmbed::Images { images }) = post.embed else {
            panic!("expected images embed");
        };
        assert_eq!(images.len(), 1);
        assert_eq!(images[0].url, "https://cdn.example/full.jpg");
        assert_eq!(images[0].width, Some(4));
        assert_eq!(images[0].height, Some(3));
    }

    #[test]
    fn maps_video_embed() {
        let output = feed_from(serde_json::json!({
            "feed": [{
                "post": {
                    "uri": "at://did:plc:alice/app.bsky.feed.post/v1",
                    "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
                    "author": { "did": "did:plc:alice", "handle": "alice.test" },
                    "record": {
                        "$type": "app.bsky.feed.post",
                        "createdAt": "2026-01-01T00:00:00.000Z",
                        "text": "Watch this"
                    },
                    "indexedAt": "2026-01-01T00:00:01.000Z",
                    "embed": {
                        "$type": "app.bsky.embed.video#view",
                        "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
                        "playlist": "https://video.bsky.app/watch/abc/playlist.m3u8",
                        "thumbnail": "https://cdn.example/video.jpg",
                        "alt": "A clip",
                        "aspectRatio": { "width": 16, "height": 9 }
                    }
                }
            }]
        }));
        let post = map_feed_post(output.feed.into_iter().next().unwrap()).unwrap();
        let Some(PostEmbed::Video {
            playlist,
            thumbnail,
            alt,
            width,
            height,
        }) = post.embed
        else {
            panic!("expected video embed");
        };
        assert_eq!(playlist, "https://video.bsky.app/watch/abc/playlist.m3u8");
        assert_eq!(thumbnail.as_deref(), Some("https://cdn.example/video.jpg"));
        assert_eq!(alt.as_deref(), Some("A clip"));
        assert_eq!(width, Some(16));
        assert_eq!(height, Some(9));
    }

    #[test]
    fn maps_gallery_embed_as_images() {
        let output = feed_from(serde_json::json!({
            "feed": [{
                "post": {
                    "uri": "at://did:plc:alice/app.bsky.feed.post/g1",
                    "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
                    "author": { "did": "did:plc:alice", "handle": "alice.test" },
                    "record": {
                        "$type": "app.bsky.feed.post",
                        "createdAt": "2026-01-01T00:00:00.000Z",
                        "text": "Gallery"
                    },
                    "indexedAt": "2026-01-01T00:00:01.000Z",
                    "embed": {
                        "$type": "app.bsky.embed.gallery#view",
                        "items": [{
                            "$type": "app.bsky.embed.gallery#viewImage",
                            "fullsize": "https://cdn.example/g.jpg",
                            "thumbnail": "https://cdn.example/gt.jpg",
                            "alt": "Gallery photo",
                            "aspectRatio": { "width": 4, "height": 3 }
                        }]
                    }
                }
            }]
        }));
        let post = map_feed_post(output.feed.into_iter().next().unwrap()).unwrap();
        let Some(PostEmbed::Images { images }) = post.embed else {
            panic!("expected gallery images");
        };
        assert_eq!(images.len(), 1);
        assert_eq!(images[0].url, "https://cdn.example/g.jpg");
        assert_eq!(images[0].alt, "Gallery photo");
        assert_eq!(images[0].width, Some(4));
    }

    #[test]
    fn maps_quote_and_record_with_media_embeds() {
        let quoted = serde_json::json!({
            "$type": "app.bsky.embed.record#viewRecord",
            "uri": "at://did:plc:bob/app.bsky.feed.post/q1",
            "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
            "author": { "did": "did:plc:bob", "handle": "bob.test", "displayName": "Bob" },
            "value": {
                "$type": "app.bsky.feed.post",
                "createdAt": "2026-01-01T00:00:00.000Z",
                "text": "Quoted text"
            },
            "indexedAt": "2026-01-01T00:00:01.000Z",
            "embeds": [{
                "$type": "app.bsky.embed.images#view",
                "images": [{
                    "thumb": "https://cdn.example/qt.jpg",
                    "fullsize": "https://cdn.example/qf.jpg",
                    "alt": "Quoted photo"
                }]
            }]
        });
        let output = feed_from(serde_json::json!({
            "feed": [{
                "post": {
                    "uri": "at://did:plc:alice/app.bsky.feed.post/q2",
                    "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
                    "author": { "did": "did:plc:alice", "handle": "alice.test" },
                    "record": {
                        "$type": "app.bsky.feed.post",
                        "createdAt": "2026-01-01T00:00:00.000Z",
                        "text": "Look"
                    },
                    "indexedAt": "2026-01-01T00:00:01.000Z",
                    "embed": {
                        "$type": "app.bsky.embed.recordWithMedia#view",
                        "record": { "record": quoted },
                        "media": {
                            "$type": "app.bsky.embed.video#view",
                            "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
                            "playlist": "https://video.bsky.app/watch/x/playlist.m3u8"
                        }
                    }
                }
            }]
        }));
        let post = map_feed_post(output.feed.into_iter().next().unwrap()).unwrap();
        let Some(PostEmbed::RecordWithMedia {
            record,
            unavailable,
            media,
        }) = post.embed
        else {
            panic!("expected recordWithMedia embed");
        };
        assert!(unavailable.is_none());
        let quote = record.expect("quoted post");
        assert_eq!(quote.author.handle, "bob.test");
        assert_eq!(quote.text, "Quoted text");
        assert!(matches!(media.as_ref(), PostEmbed::Video { .. }));
        let media = quote.media.expect("quoted media");
        assert!(matches!(media.as_ref(), PostEmbed::Images { .. }));
    }

    #[test]
    fn marks_unavailable_quote_embeds() {
        let output = feed_from(serde_json::json!({
            "feed": [{
                "post": {
                    "uri": "at://did:plc:alice/app.bsky.feed.post/q3",
                    "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
                    "author": { "did": "did:plc:alice", "handle": "alice.test" },
                    "record": {
                        "$type": "app.bsky.feed.post",
                        "createdAt": "2026-01-01T00:00:00.000Z",
                        "text": "Gone"
                    },
                    "indexedAt": "2026-01-01T00:00:01.000Z",
                    "embed": {
                        "$type": "app.bsky.embed.record#view",
                        "record": {
                            "$type": "app.bsky.embed.record#viewDetached",
                            "detached": true,
                            "uri": "at://did:plc:bob/app.bsky.feed.post/q1"
                        }
                    }
                }
            }]
        }));
        let post = map_feed_post(output.feed.into_iter().next().unwrap()).unwrap();
        let Some(PostEmbed::Record {
            record,
            unavailable,
        }) = post.embed
        else {
            panic!("expected record embed");
        };
        assert!(record.is_none());
        assert!(matches!(unavailable, Some(QuoteUnavailable::Detached)));
    }

    #[test]
    fn skips_posts_with_malformed_records() {
        let output = feed_from(serde_json::json!({
            "feed": [{
                "post": {
                    "uri": "at://did:plc:alice/app.bsky.feed.post/5",
                    "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
                    "author": { "did": "did:plc:alice", "handle": "alice.test" },
                    "record": { "$type": "app.bsky.feed.post" },
                    "indexedAt": "2026-01-01T00:00:01.000Z"
                }
            }]
        }));
        let post = map_feed_post(output.feed.into_iter().next().unwrap());
        assert!(post.is_none());
    }

    #[test]
    fn http_url_validation() {
        assert!(is_http_url("https://example.com/a"));
        assert!(is_http_url("http://example.com"));
        assert!(!is_http_url("javascript:alert(1)"));
        assert!(!is_http_url("not a url"));
    }
}
