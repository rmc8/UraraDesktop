use serde::{Deserialize, Serialize};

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
    Video {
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
    /// Preference item id used to reorder/pin saved feeds in `putPreferences`.
    pub id: String,
    pub uri: String,
    pub title: String,
    pub pinned: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_handle: Option<String>,
}

/// A discoverable feed shown in Explore.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExploreFeedSummary {
    pub uri: String,
    pub title: String,
    #[serde(skip_serializing_if = "core::option::Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "core::option::Option::is_none")]
    pub avatar: Option<String>,
    #[serde(skip_serializing_if = "core::option::Option::is_none")]
    pub creator_handle: Option<String>,
}

/// One saved-feed preference item sent back by the account settings UI.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedFeedPreferenceInput {
    #[serde(default)]
    pub id: String,
    pub value: String,
    #[serde(default)]
    pub pinned: bool,
}

/// One member of a user list.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListMemberSummary {
    /// AT-URI of the `app.bsky.graph.listitem` record.
    pub uri: String,
    pub did: String,
    pub handle: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
}

/// One page of list members.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListMemberPage {
    pub members: Vec<ListMemberSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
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
#[expect(
    clippy::struct_excessive_bools,
    reason = "TimelinePost mirrors the AT Protocol feed view flags"
)]
pub struct TimelinePost {
    pub id: String,
    pub cid: String,
    pub author: PostAuthor,
    pub created_at: String,
    /// When the `AppView` first indexed the post (unchanged by edits).
    pub indexed_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edited_at: Option<String>,
    pub text: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub langs: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facets: Option<Vec<PostFacet>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embed: Option<PostEmbed>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<String>,
    pub stats: PostStats,
    pub liked: bool,
    pub reposted: bool,
    pub bookmarked: bool,
    pub reply_disabled: bool,
    pub is_reply: bool,
    pub is_repost: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reposted_by_did: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reposted_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reposted_by_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parent_did: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_parent_handle: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reply_parent_following: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub like_uri: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repost_uri: Option<String>,
    /// CID of the quoted record stored in this post's record embed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quoted_cid: Option<String>,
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
    #[serde(default)]
    pub verified: bool,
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
        collection: Option<QuotedCollection>,
        #[serde(skip_serializing_if = "Option::is_none")]
        unavailable: Option<QuoteUnavailable>,
    },
    RecordWithMedia {
        #[serde(skip_serializing_if = "Option::is_none")]
        record: Option<QuotedPost>,
        #[serde(skip_serializing_if = "Option::is_none")]
        collection: Option<QuotedCollection>,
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
    pub cid: String,
    pub author: PostAuthor,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facets: Option<Vec<PostFacet>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edited_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media: Option<Box<PostEmbed>>,
}

/// Quoted feed, list, or starter pack preview shown inside a record embed.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotedCollection {
    pub kind: String,
    pub uri: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub creator_handle: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_avatar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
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
