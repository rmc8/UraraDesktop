use super::mapper::{map_bookmark_view, map_feed_post};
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
        (r#"{"kind":"video"}"#, TimelineFeed::Video { actor: None }),
        (
            r#"{"kind":"video","actor":"alice.test"}"#,
            TimelineFeed::Video {
                actor: Some("alice.test".into()),
            },
        ),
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
                    "avatar": "https://example.com/avatar.png",
                    "verification": {
                        "verifiedStatus": "valid",
                        "trustedVerifierStatus": "none",
                        "verifications": []
                    }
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
                    "bookmarked": true,
                    "replyDisabled": true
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
    assert!(post.author.verified);
    assert_eq!(post.stats.likes, 4);
    assert!(post.liked);
    assert!(!post.reposted);
    assert!(post.bookmarked);
    assert!(post.reply_disabled);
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
                    "by": { "did": "did:plc:alice", "handle": "alice.test", "displayName": "Alice" },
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
    assert_eq!(posts[1].reposted_by_did.as_deref(), Some("did:plc:alice"));
    assert_eq!(posts[1].reposted_by.as_deref(), Some("alice.test"));
    assert_eq!(posts[1].reposted_by_name.as_deref(), Some("Alice"));
}

#[test]
fn maps_reply_parent_author_and_following() {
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
                        "text": "Reply"
                    },
                    "indexedAt": "2026-01-01T00:00:01.000Z"
                },
                "reply": {
                    "root": {
                        "$type": "app.bsky.feed.defs#postView",
                        "uri": "at://did:plc:bob/app.bsky.feed.post/0",
                        "cid": cid,
                        "author": {
                            "did": "did:plc:bob",
                            "handle": "bob.test",
                            "viewer": { "following": "at://did:plc:me/app.bsky.graph.follow/1" }
                        },
                        "record": {
                            "$type": "app.bsky.feed.post",
                            "createdAt": "2026-01-01T00:00:00.000Z",
                            "text": "Parent"
                        },
                        "indexedAt": "2026-01-01T00:00:00.000Z"
                    },
                    "parent": {
                        "$type": "app.bsky.feed.defs#postView",
                        "uri": "at://did:plc:bob/app.bsky.feed.post/0",
                        "cid": cid,
                        "author": {
                            "did": "did:plc:bob",
                            "handle": "bob.test",
                            "viewer": { "following": "at://did:plc:me/app.bsky.graph.follow/1" }
                        },
                        "record": {
                            "$type": "app.bsky.feed.post",
                            "createdAt": "2026-01-01T00:00:00.000Z",
                            "text": "Parent"
                        },
                        "indexedAt": "2026-01-01T00:00:00.000Z"
                    }
                }
            }
        ]
    }));
    let get_timeline::OutputData { feed, .. } = output;
    let posts: Vec<_> = feed.into_iter().filter_map(map_feed_post).collect();

    assert_eq!(posts.len(), 1);
    assert_eq!(posts[0].reply_parent_did.as_deref(), Some("did:plc:bob"));
    assert_eq!(posts[0].reply_parent_handle.as_deref(), Some("bob.test"));
    assert!(posts[0].reply_parent_following);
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
        ..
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
        ..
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
