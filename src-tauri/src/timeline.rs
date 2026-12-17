use std::sync::Arc;

use atrium_api::app::bsky::embed::external::ViewDataRefs as ExternalViewDataRefs;
use atrium_api::app::bsky::feed::defs::{FeedViewPost, PostView, PostViewEmbedRefs};
use atrium_api::app::bsky::feed::post;
use atrium_api::app::bsky::feed::{get_feed, get_posts, get_timeline};
use atrium_api::types::{Object, TryFromUnknown, Union};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::auth::ViewerAgent;
use crate::error::AppError;

/// Bluesky's curated Discover feed.
const DISCOVER_FEED_URI: &str =
    "at://did:plc:z72i7hdynmk6r22z27h6tvur/app.bsky.feed.generator/whats-hot";

/// Which timeline feed to fetch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TimelineFeed {
    Following,
    Discover,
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
pub struct TimelinePost {
    pub id: String,
    pub author: PostAuthor,
    pub created_at: String,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embed: Option<PostEmbed>,
    pub stats: PostStats,
    pub liked: bool,
    pub reposted: bool,
    pub bookmarked: bool,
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
        article: bool,
    },
    Images {
        images: Vec<PostImage>,
    },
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
    agent: &Arc<ViewerAgent>,
    feed_kind: TimelineFeed,
    cursor: Option<String>,
) -> Result<TimelinePage, AppError> {
    let (feed, cursor) = match feed_kind {
        TimelineFeed::Following => {
            let params = get_timeline::ParametersData {
                algorithm: None,
                cursor,
                limit: None,
                since: None,
            };
            let output = agent
                .api
                .app
                .bsky
                .feed
                .get_timeline(params.into())
                .await
                .map_err(|error| AppError::Timeline(error.to_string()))?;
            (output.data.feed, output.data.cursor)
        }
        TimelineFeed::Discover => {
            let params = get_feed::ParametersData {
                cursor,
                feed: DISCOVER_FEED_URI.to_string(),
                limit: None,
            };
            let output = agent
                .api
                .app
                .bsky
                .feed
                .get_feed(params.into())
                .await
                .map_err(|error| AppError::Timeline(error.to_string()))?;
            (output.data.feed, output.data.cursor)
        }
    };

    Ok(TimelinePage {
        posts: feed.into_iter().filter_map(map_feed_post).collect(),
        cursor,
    })
}

/// Hydrate posts by AT-URI for live timeline updates.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the `getPosts` request fails.
pub async fn fetch_posts(
    agent: &Arc<ViewerAgent>,
    uris: Vec<String>,
) -> Result<Vec<TimelinePost>, AppError> {
    if uris.is_empty() {
        return Ok(Vec::new());
    }
    let params = get_posts::ParametersData { uris };
    let output = agent
        .api
        .app
        .bsky
        .feed
        .get_posts(params.into())
        .await
        .map_err(|error| AppError::Timeline(error.to_string()))?;
    Ok(output
        .data
        .posts
        .into_iter()
        .filter_map(map_post_view)
        .collect())
}

fn map_feed_post(item: FeedViewPost) -> Option<TimelinePost> {
    let Object {
        data: feed_item, ..
    } = item;
    map_post_view(feed_item.post)
}

fn map_post_view(post_view: PostView) -> Option<TimelinePost> {
    let Object { data: post, .. } = post_view;

    let record = match post::RecordData::try_from_unknown(post.record) {
        Ok(record) => record,
        Err(error) => {
            eprintln!("skipping timeline post {}: {error}", post.uri);
            return None;
        }
    };

    let created_at = record.created_at.as_str().to_string();
    let text = record.text;

    let (liked, reposted, bookmarked) = post.viewer.map_or((false, false, false), |viewer| {
        (
            viewer.like.is_some(),
            viewer.repost.is_some(),
            viewer.bookmarked.unwrap_or(false),
        )
    });

    let Object { data: author, .. } = post.author;
    let stats = PostStats {
        replies: post.reply_count.unwrap_or(0),
        reposts: post.repost_count.unwrap_or(0),
        likes: post.like_count.unwrap_or(0),
    };
    let embed = map_embed(post.embed);

    Some(TimelinePost {
        id: post.uri,
        author: PostAuthor {
            did: author.did.into(),
            display_name: author.display_name,
            handle: author.handle.into(),
            avatar: author.avatar,
        },
        created_at,
        text,
        embed,
        stats,
        liked,
        reposted,
        bookmarked,
    })
}

fn map_embed(embed: Option<Union<PostViewEmbedRefs>>) -> Option<PostEmbed> {
    let Some(Union::Refs(refs)) = embed else {
        return None;
    };

    match refs {
        PostViewEmbedRefs::AppBskyEmbedExternalView(view) => {
            let Object { data: view, .. } = *view;
            let Object { data: external, .. } = view.external;
            if !is_http_url(&external.uri) {
                return None;
            }

            let article_data = match view.data {
                Some(Union::Refs(ExternalViewDataRefs::ViewArticle(article))) => Some(*article),
                _ => None,
            };
            let article = article_data.is_some();
            let reading_time_minutes = external.reading_time.or_else(|| {
                article_data.and_then(|article| {
                    let Object { data: article, .. } = article;
                    article
                        .reading_time
                        .and_then(|minutes| i64::try_from(minutes.get()).ok())
                })
            });
            let source = external.source.map(|source| {
                let Object { data: source, .. } = source;
                source.title
            });

            Some(PostEmbed::External {
                uri: external.uri,
                title: external.title,
                description: external.description,
                source,
                reading_time_minutes,
                article,
            })
        }
        PostViewEmbedRefs::AppBskyEmbedImagesView(view) => {
            let Object { data: view, .. } = *view;
            let images: Vec<PostImage> = view
                .images
                .into_iter()
                .filter(|image| is_http_url(&image.fullsize))
                .map(|image| {
                    let Object { data: image, .. } = image;
                    let width = image.aspect_ratio.as_ref().map(|ratio| ratio.width.get());
                    let height = image.aspect_ratio.as_ref().map(|ratio| ratio.height.get());
                    PostImage {
                        url: image.fullsize,
                        alt: image.alt,
                        width,
                        height,
                    }
                })
                .collect();

            if images.is_empty() {
                None
            } else {
                Some(PostEmbed::Images { images })
            }
        }
        _ => None,
    }
}

fn is_http_url(uri: &str) -> bool {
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
            serde_json::from_str::<TimelineFeed>("\"following\"").unwrap(),
            TimelineFeed::Following
        );
        assert_eq!(
            serde_json::from_str::<TimelineFeed>("\"discover\"").unwrap(),
            TimelineFeed::Discover
        );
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
            article,
            ..
        }) = post.embed
        else {
            panic!("expected external embed");
        };
        assert_eq!(uri, "https://example.com/article");
        assert_eq!(source.as_deref(), Some("Pub"));
        assert_eq!(reading_time_minutes, Some(3));
        assert!(article);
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
