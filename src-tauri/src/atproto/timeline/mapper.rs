use atrium_api::app::bsky::actor::defs::ProfileViewBasic;
use atrium_api::app::bsky::bookmark::defs::{BookmarkView, BookmarkViewItemRefs};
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
    FeedViewPost, FeedViewPostReasonRefs, PostView, PostViewEmbedRefs, ReplyRefParentRefs,
};
use atrium_api::app::bsky::feed::post;
use atrium_api::app::bsky::graph::starterpack::RecordData as StarterPackRecord;
use atrium_api::app::bsky::richtext::facet;
use atrium_api::app::bsky::richtext::facet::MainFeaturesItem;
use atrium_api::com::atproto::repo::strong_ref;
use atrium_api::types::{Object, TryFromUnknown, Union};
use url::Url;

use super::models::{
    PostAuthor, PostEmbed, PostFacet, PostFacetFeature, PostImage, PostStats, QuoteUnavailable,
    QuotedCollection, QuotedPost, StandardSiteInfo, StandardSiteKind, TimelinePost,
};

fn is_verified(
    verification: Option<atrium_api::app::bsky::actor::defs::VerificationState>,
) -> bool {
    verification.is_some_and(|verification| {
        let Object { data, .. } = verification;
        data.verified_status == "valid"
    })
}

pub(super) fn map_bookmark_view(bookmark: BookmarkView) -> Option<TimelinePost> {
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

pub(super) fn map_feed_post(item: FeedViewPost) -> Option<TimelinePost> {
    let Object {
        data: feed_item, ..
    } = item;
    let (is_repost, reposted_by_did, reposted_by, reposted_by_name) = match feed_item.reason {
        Some(Union::Refs(FeedViewPostReasonRefs::ReasonRepost(reason))) => {
            let Object { data: reason, .. } = *reason;
            let Object { data: by, .. } = reason.by;
            (
                true,
                Some(by.did.as_str().to_string()),
                Some(by.handle.as_str().to_string()),
                by.display_name,
            )
        }
        _ => (false, None, None, None),
    };
    let is_reply = feed_item.reply.is_some();
    let (reply_parent_did, reply_parent_handle, reply_parent_following) = feed_item
        .reply
        .as_ref()
        .and_then(|reply| match &reply.data.parent {
            Union::Refs(ReplyRefParentRefs::PostView(parent)) => {
                let Object { data: parent, .. } = parent.as_ref();
                let Object { data: author, .. } = &parent.author;
                let following = author
                    .viewer
                    .as_ref()
                    .is_some_and(|viewer| viewer.data.following.is_some());
                Some((
                    Some(author.did.as_str().to_string()),
                    Some(author.handle.as_str().to_string()),
                    following,
                ))
            }
            _ => None,
        })
        .unwrap_or((None, None, false));
    let mut post = map_post_view(feed_item.post)?;
    post.is_reply = post.is_reply || is_reply;
    post.is_repost = is_repost;
    post.reposted_by_did = reposted_by_did;
    post.reposted_by = reposted_by;
    post.reposted_by_name = reposted_by_name;
    post.reply_parent_did = reply_parent_did;
    post.reply_parent_handle = reply_parent_handle;
    post.reply_parent_following = reply_parent_following;
    Some(post)
}

/// Reads the optional client name a post was published with.
fn extract_via(record: &atrium_api::types::Unknown) -> Option<String> {
    let value = serde_json::to_value(record).ok()?;
    let via = value.get("via")?.as_str()?.trim();
    (!via.is_empty()).then(|| via.to_owned())
}

/// Extract the strongRef CID stored in the post record's quote embed.
fn extract_quoted_cid(record: &atrium_api::types::Unknown) -> Option<String> {
    let value = serde_json::to_value(record).ok()?;
    let embed = value.get("embed")?;
    let embed_type = embed.get("$type").and_then(serde_json::Value::as_str);
    let record_ref = match embed_type {
        Some("app.bsky.embed.record") => embed.get("record")?,
        Some("app.bsky.embed.recordWithMedia") => embed
            .get("record")
            .and_then(|record| record.get("record"))
            .or_else(|| embed.get("record"))?,
        _ => return None,
    };
    let cid = record_ref
        .get("cid")
        .and_then(serde_json::Value::as_str)
        .or_else(|| {
            record_ref
                .get("record")
                .and_then(|record| record.get("cid"))
                .and_then(serde_json::Value::as_str)
        })?
        .trim();
    (!cid.is_empty()).then(|| cid.to_owned())
}

pub(crate) fn map_post_view(post_view: PostView) -> Option<TimelinePost> {
    let Object { data: post, .. } = post_view;

    let via = extract_via(&post.record);
    let quoted_cid = extract_quoted_cid(&post.record);
    let record = match post::RecordData::try_from_unknown(post.record) {
        Ok(record) => record,
        Err(error) => {
            eprintln!("skipping timeline post {}: {error}", post.uri);
            return None;
        }
    };

    let created_at = record.created_at.as_str().to_string();
    let indexed_at = post.indexed_at.as_str().to_string();
    let is_reply = record.reply.is_some();
    let facets = map_facets(&record.text, record.facets);
    let langs = record
        .langs
        .clone()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|lang| {
            serde_json::to_value(&lang)
                .ok()?
                .as_str()
                .map(str::to_owned)
        })
        .collect::<Vec<_>>();
    let text = record.text;

    let (liked, reposted, bookmarked, reply_disabled, like_uri, repost_uri) = match post.viewer {
        Some(viewer) => {
            let Object { data: viewer, .. } = viewer;
            let liked = viewer.like.is_some();
            let reposted = viewer.repost.is_some();
            let bookmarked = viewer.bookmarked.unwrap_or(false);
            let reply_disabled = viewer.reply_disabled.unwrap_or(false);
            (
                liked,
                reposted,
                bookmarked,
                reply_disabled,
                viewer.like,
                viewer.repost,
            )
        }
        None => (false, false, false, false, None, None),
    };

    let Object { data: author, .. } = post.author;
    let verified = is_verified(author.verification);
    let stats = PostStats {
        replies: post.reply_count.unwrap_or(0),
        reposts: post.repost_count.unwrap_or(0),
        likes: post.like_count.unwrap_or(0),
    };
    let embed = map_embed(post.embed);
    let labels = post.labels.map_or_default(|labels| {
        labels
            .into_iter()
            .filter_map(|label| {
                let Object { data: label, .. } = label;
                let val = label.val.trim().to_string();
                (!val.is_empty() && !label.neg.unwrap_or(false)).then_some(val)
            })
            .collect()
    });

    Some(TimelinePost {
        id: post.uri,
        cid: post.cid.as_ref().to_string(),
        author: PostAuthor {
            did: author.did.into(),
            display_name: author.display_name,
            handle: author.handle.into(),
            avatar: author.avatar,
            verified,
        },
        created_at,
        indexed_at,
        edited_at: post.edited_at.map(|value| value.as_str().to_string()),
        text,
        langs,
        via,
        facets,
        embed,
        labels,
        stats,
        liked,
        reposted,
        bookmarked,
        reply_disabled,
        is_reply,
        is_repost: false,
        reposted_by_did: None,
        reposted_by: None,
        reposted_by_name: None,
        reply_parent_did: None,
        reply_parent_handle: None,
        reply_parent_following: false,
        like_uri,
        repost_uri,
        quoted_cid,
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
    let verified = is_verified(author.verification);
    PostAuthor {
        did: author.did.into(),
        display_name: author.display_name,
        handle: author.handle.into(),
        avatar: author.avatar.filter(|url| is_http_url(url)),
        verified,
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

fn clean_collection_text(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

fn map_record_view(
    view: RecordView,
) -> (
    Option<QuotedPost>,
    Option<QuotedCollection>,
    Option<QuoteUnavailable>,
) {
    let Object { data: view, .. } = view;
    let Union::Refs(refs) = view.record else {
        return (None, None, Some(QuoteUnavailable::Unsupported));
    };
    match refs {
        ViewRecordRefs::ViewRecord(record) => {
            let Object { data: record, .. } = *record;
            let Ok(post_record) = post::RecordData::try_from_unknown(record.value) else {
                return (None, None, Some(QuoteUnavailable::Unsupported));
            };
            let media = record
                .embeds
                .and_then(|embeds| embeds.into_iter().find_map(map_quoted_media));
            let facets = map_facets(&post_record.text, post_record.facets);
            (
                Some(QuotedPost {
                    uri: record.uri,
                    cid: record.cid.as_ref().to_string(),
                    author: map_record_author(record.author),
                    text: post_record.text,
                    facets,
                    created_at: Some(post_record.created_at.as_str().to_string()),
                    edited_at: record.edited_at.map(|value| value.as_str().to_string()),
                    media: media.map(Box::new),
                }),
                None,
                None,
            )
        }
        ViewRecordRefs::AppBskyFeedDefsGeneratorView(view) => {
            let Object {
                data: generator, ..
            } = *view;
            let Object { data: creator, .. } = generator.creator;
            (
                None,
                Some(QuotedCollection {
                    kind: "feed".into(),
                    uri: generator.uri,
                    name: generator.display_name,
                    description: clean_collection_text(generator.description),
                    creator_handle: creator.handle.as_str().to_string(),
                    creator_name: clean_collection_text(creator.display_name),
                    creator_avatar: creator.avatar.filter(|url| is_http_url(url)),
                    avatar: generator.avatar.filter(|url| is_http_url(url)),
                    count: generator.like_count,
                }),
                None,
            )
        }
        ViewRecordRefs::AppBskyGraphDefsListView(view) => {
            let Object { data: list, .. } = *view;
            let Object { data: creator, .. } = list.creator;
            (
                None,
                Some(QuotedCollection {
                    kind: "list".into(),
                    uri: list.uri,
                    name: list.name,
                    description: clean_collection_text(list.description),
                    creator_handle: creator.handle.as_str().to_string(),
                    creator_name: clean_collection_text(creator.display_name),
                    creator_avatar: creator.avatar.filter(|url| is_http_url(url)),
                    avatar: list.avatar.filter(|url| is_http_url(url)),
                    count: list.list_item_count,
                }),
                None,
            )
        }
        ViewRecordRefs::AppBskyGraphDefsStarterPackViewBasic(view) => {
            let Object { data: pack, .. } = *view;
            let Ok(record) = StarterPackRecord::try_from_unknown(pack.record) else {
                return (None, None, Some(QuoteUnavailable::Unsupported));
            };
            let Object { data: creator, .. } = pack.creator;
            (
                None,
                Some(QuotedCollection {
                    kind: "starterPack".into(),
                    uri: pack.uri,
                    name: record.name,
                    description: clean_collection_text(record.description),
                    creator_handle: creator.handle.as_str().to_string(),
                    creator_name: clean_collection_text(creator.display_name),
                    creator_avatar: creator.avatar.filter(|url| is_http_url(url)),
                    avatar: None,
                    count: pack.list_item_count.or(pack.joined_all_time_count),
                }),
                None,
            )
        }
        ViewRecordRefs::ViewBlocked(_) => (None, None, Some(QuoteUnavailable::Blocked)),
        ViewRecordRefs::ViewDetached(_) => (None, None, Some(QuoteUnavailable::Detached)),
        ViewRecordRefs::ViewNotFound(_) => (None, None, Some(QuoteUnavailable::NotFound)),
        ViewRecordRefs::AppBskyLabelerDefsLabelerView(_) => {
            (None, None, Some(QuoteUnavailable::Unsupported))
        }
    }
}

fn map_record_embed(view: RecordView) -> PostEmbed {
    let (record, collection, unavailable) = map_record_view(view);
    PostEmbed::Record {
        record,
        collection,
        unavailable,
    }
}

fn map_record_with_media_view(
    view: atrium_api::app::bsky::embed::record_with_media::View,
) -> Option<PostEmbed> {
    let Object { data: view, .. } = view;
    let (record, collection, unavailable) = map_record_view(view.record);
    let media = map_media_union(view.media);
    match media {
        Some(media) if record.is_some() || collection.is_some() || unavailable.is_some() => {
            Some(PostEmbed::RecordWithMedia {
                record,
                collection,
                unavailable,
                media: Box::new(media),
            })
        }
        Some(media) => Some(media),
        None if record.is_some() || collection.is_some() || unavailable.is_some() => {
            Some(PostEmbed::Record {
                record,
                collection,
                unavailable,
            })
        }
        None => None,
    }
}

pub(crate) fn is_http_url(uri: &str) -> bool {
    Url::parse(uri).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
}
