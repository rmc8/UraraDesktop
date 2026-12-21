use super::follow::build_follow_record;
use super::post::{
    FacetCandidate, LinkAssociatedRef, UploadedImage, associated_refs_payload, build_poll_record,
    build_post_record, build_post_record_with_options, build_post_record_with_poll,
    build_threadgate_record, decode_image, extract_standard_site_uris, find_facets,
    parse_associated_refs, validate_langs, validate_self_labels,
};
use super::standard_site::build_standard_site_record;
use super::*;

const POST_URI: &str = "at://did:plc:alice/app.bsky.feed.post/abc";
const POST_CID: &str = "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku";

#[test]
fn parses_at_uris_strictly() {
    assert!(parse_at_uri(POST_URI).is_ok());
    assert!(parse_at_uri("https://example.com/post").is_err());
    assert!(parse_at_uri("at://did:plc:alice/app.bsky.feed.post").is_err());
    assert!(parse_at_uri("at://did:plc:alice/app.bsky.feed.post/abc/extra").is_err());
    assert!(parse_at_uri("at://did:plc:alice/app.bsky.feed.post/a b").is_err());
}

#[test]
fn builds_subject_records_with_type_and_subject() {
    let record = build_subject_record("app.bsky.feed.like", POST_URI, POST_CID).unwrap();
    let json = serde_json::to_value(record).unwrap();
    assert_eq!(json["$type"], "app.bsky.feed.like");
    assert_eq!(json["subject"]["uri"], POST_URI);
    assert_eq!(json["subject"]["cid"], POST_CID);
    assert!(json["createdAt"].is_string());
}

#[test]
fn rejects_wrong_subject_and_cid() {
    assert!(build_subject_record("app.bsky.feed.like", POST_URI, "not-a-cid").is_err());
    assert!(
        build_subject_record(
            "app.bsky.feed.like",
            "at://did:plc:alice/app.bsky.graph.follow/abc",
            POST_CID
        )
        .is_err()
    );
}

#[test]
fn builds_standard_site_reaction_records() {
    let document =
        build_standard_site_record(false, "at://did:plc:alice/site.standard.document/post-1")
            .unwrap();
    let json = serde_json::to_value(document).unwrap();
    assert_eq!(json["$type"], "site.standard.graph.recommend");
    assert_eq!(
        json["document"],
        "at://did:plc:alice/site.standard.document/post-1"
    );
    assert!(json["createdAt"].is_string());

    let publication =
        build_standard_site_record(true, "at://did:plc:alice/site.standard.publication/main")
            .unwrap();
    let json = serde_json::to_value(publication).unwrap();
    assert_eq!(json["$type"], "site.standard.graph.subscription");
    assert_eq!(
        json["publication"],
        "at://did:plc:alice/site.standard.publication/main"
    );

    assert!(
        build_standard_site_record(false, "at://did:plc:alice/site.standard.publication/main")
            .is_err()
    );
    assert!(build_standard_site_record(true, "https://example.com/publication").is_err());
}

#[test]
fn builds_follow_records_with_subject_did() {
    let record = build_follow_record("did:plc:bob").unwrap();
    let json = serde_json::to_value(record).unwrap();
    assert_eq!(json["$type"], "app.bsky.graph.follow");
    assert_eq!(json["subject"], "did:plc:bob");
    assert!(json["createdAt"].is_string());
    assert!(build_follow_record("bob.test").is_err());
}

#[test]
fn finds_link_tag_and_mention_facets() {
    let text = "見て https://example.com/a. @alice.test #青空";
    let facets = find_facets(text);
    assert_eq!(facets.len(), 3);
    match &facets[0] {
        FacetCandidate::Link { start, end, uri } => {
            assert_eq!(&text[*start..*end], "https://example.com/a");
            assert_eq!(uri, "https://example.com/a");
        }
        _ => panic!("expected link"),
    }
    match &facets[1] {
        FacetCandidate::Mention { start, end, handle } => {
            assert_eq!(&text[*start..*end], "@alice.test");
            assert_eq!(handle, "alice.test");
        }
        _ => panic!("expected mention"),
    }
    match &facets[2] {
        FacetCandidate::Tag { start, end, tag } => {
            assert_eq!(&text[*start..*end], "#青空");
            assert_eq!(tag, "青空");
        }
        _ => panic!("expected tag"),
    }
}

#[test]
fn builds_post_records_for_replies_and_quotes() {
    let root = PostReference {
        uri: POST_URI.into(),
        cid: POST_CID.into(),
    };
    let parent = PostReference {
        uri: "at://did:plc:alice/app.bsky.feed.post/parent".into(),
        cid: POST_CID.into(),
    };
    let record = build_post_record(
        "Hello",
        Some(&root),
        Some(&parent),
        Some(&root),
        vec![],
        &[],
    )
    .unwrap();
    let json = serde_json::to_value(record).unwrap();
    assert_eq!(json["$type"], "app.bsky.feed.post");
    assert_eq!(json["text"], "Hello");
    assert_eq!(json["via"], "Urara Desktop");
    assert_eq!(json["reply"]["root"]["uri"], POST_URI);
    assert_eq!(json["reply"]["parent"]["cid"], POST_CID);
    assert_eq!(json["embed"]["$type"], "app.bsky.embed.record");
    assert_eq!(json["embed"]["record"]["uri"], POST_URI);

    assert!(build_post_record("", None, None, None, vec![], &[]).is_err());
    assert!(build_post_record("Hi", Some(&root), None, None, vec![], &[]).is_err());
    assert!(build_post_record("", None, None, Some(&root), vec![], &[]).is_ok());

    let bad = PostReference {
        uri: POST_URI.into(),
        cid: "not-a-cid".into(),
    };
    assert!(build_post_record("Hi", None, None, Some(&bad), vec![], &[]).is_err());
}

#[test]
fn validates_and_embeds_self_labels() {
    assert_eq!(
        validate_self_labels(Some(&["sexual".into(), "sexual".into()])).unwrap(),
        vec!["sexual".to_string()]
    );
    assert!(validate_self_labels(Some(&["unknown".into()])).is_err());
    assert_eq!(validate_self_labels(None).unwrap(), Vec::<String>::new());

    let record = build_post_record_with_options(
        "Labeled",
        None,
        None,
        None,
        vec![],
        &[],
        None,
        &[],
        &["nudity".to_string()],
    )
    .unwrap();
    let json = serde_json::to_value(record).unwrap();
    assert_eq!(json["labels"]["$type"], "com.atproto.label.defs#selfLabels");
    assert_eq!(json["labels"]["values"][0]["val"], "nudity");
}

#[test]
fn builds_image_and_record_with_media_embeds() {
    let image = UploadedImage {
        blob: serde_json::json!({
            "$type": "blob",
            "ref": { "$link": POST_CID },
            "mimeType": "image/jpeg",
            "size": 10,
        }),
        alt: "A cat".into(),
        width: Some(640),
        height: Some(480),
    };
    let quote = PostReference {
        uri: POST_URI.into(),
        cid: POST_CID.into(),
    };

    let images_only =
        build_post_record("", None, None, None, vec![], std::slice::from_ref(&image)).unwrap();
    let json = serde_json::to_value(images_only).unwrap();
    assert_eq!(json["embed"]["$type"], "app.bsky.embed.images");
    assert_eq!(json["embed"]["images"][0]["alt"], "A cat");
    assert_eq!(json["embed"]["images"][0]["image"]["$type"], "blob");
    assert_eq!(json["embed"]["images"][0]["aspectRatio"]["width"], 640);
    assert_eq!(json["embed"]["images"][0]["aspectRatio"]["height"], 480);

    let combined = build_post_record(
        "Look",
        None,
        None,
        Some(&quote),
        vec![],
        std::slice::from_ref(&image),
    )
    .unwrap();
    let json = serde_json::to_value(combined).unwrap();
    assert_eq!(json["embed"]["$type"], "app.bsky.embed.recordWithMedia");
    assert_eq!(json["embed"]["record"]["$type"], "app.bsky.embed.record");
    assert_eq!(json["embed"]["record"]["record"]["uri"], POST_URI);
    assert_eq!(json["embed"]["media"]["$type"], "app.bsky.embed.images");

    let too_many = vec![image; MAX_POST_IMAGES + 1];
    assert!(build_post_record("Hi", None, None, None, vec![], &too_many).is_err());
}

#[test]
fn builds_poll_records_with_subject_options_and_end_time() {
    let record = build_poll_record(
        POST_URI,
        POST_CID,
        &["Yes".into(), " No ".into()],
        "2026-01-02T00:00:00.000Z",
    )
    .unwrap();
    let json = serde_json::to_value(record).unwrap();
    assert_eq!(json["$type"], "tech.tokimeki.poll.poll");
    assert_eq!(json["subject"]["uri"], POST_URI);
    assert_eq!(json["subject"]["cid"], POST_CID);
    assert_eq!(json["options"], serde_json::json!(["Yes", "No"]));
    assert_eq!(json["endsAt"], "2026-01-02T00:00:00.000Z");

    assert!(
        build_poll_record(
            POST_URI,
            POST_CID,
            &["Only".into()],
            "2026-01-02T00:00:00.000Z"
        )
        .is_err()
    );
    assert!(
        build_poll_record(
            POST_URI,
            POST_CID,
            &["A".into(), " ".into()],
            "2026-01-02T00:00:00.000Z"
        )
        .is_err()
    );
    assert!(build_poll_record(POST_URI, POST_CID, &["A".into(), "B".into()], "tomorrow").is_err());
}

#[test]
fn embeds_polls_and_rejects_poll_with_images() {
    let poll = serde_json::json!({
        "$type": "app.bsky.embed.external",
        "external": {
            "uri": "https://poll.tokimeki.tech/p/did:plc:alice/abc",
            "title": "Poll: Yes / No",
            "description": "Yes / No"
        }
    });
    let record =
        build_post_record_with_poll("Vote", None, None, None, vec![], &[], Some(poll.clone()))
            .unwrap();
    let json = serde_json::to_value(record).unwrap();
    assert_eq!(json["embed"], poll);

    let quote = PostReference {
        uri: POST_URI.into(),
        cid: POST_CID.into(),
    };
    let combined = build_post_record_with_poll(
        "Vote",
        None,
        None,
        Some(&quote),
        vec![],
        &[],
        Some(poll.clone()),
    )
    .unwrap();
    let json = serde_json::to_value(combined).unwrap();
    assert_eq!(json["embed"]["$type"], "app.bsky.embed.recordWithMedia");
    assert_eq!(json["embed"]["record"]["uri"], POST_URI);
    assert_eq!(json["embed"]["media"], poll);

    let image = UploadedImage {
        blob: serde_json::json!({}),
        alt: String::new(),
        width: None,
        height: None,
    };
    assert!(
        build_post_record_with_poll("Vote", None, None, None, vec![], &[image], Some(poll))
            .is_err()
    );
}

#[test]
fn validates_base64_image_payloads() {
    let png_header = "iVBORw0KGgo="; // 8-byte PNG signature
    let mut input = PostImageInput {
        data: png_header.into(),
        alt: "Greeting".into(),
        mime_type: "image/png".into(),
        width: Some(1),
        height: Some(1),
    };
    assert_eq!(
        decode_image(&input).unwrap(),
        &[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]
    );

    input.data = format!("data:image/png;base64,{png_header}");
    assert_eq!(
        decode_image(&input).unwrap(),
        &[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]
    );

    input.mime_type = "image/svg+xml".into();
    assert!(decode_image(&input).is_err());

    input.mime_type = "image/png".into();
    input.data = "not base64!".into();
    assert!(decode_image(&input).is_err());

    // Text bytes disguised as a PNG must be rejected.
    input.data = "aGVsbG8=".into();
    assert!(decode_image(&input).is_err());
}

#[test]
fn only_deletes_own_records_from_expected_collection() {
    let did = Did::new("did:plc:alice".into()).unwrap();
    assert!(own_record_target(POST_URI, "app.bsky.feed.post", &did).is_ok());
    assert!(own_record_target(POST_URI, "app.bsky.feed.like", &did).is_err());

    let other = Did::new("did:plc:bob".into()).unwrap();
    assert!(own_record_target(POST_URI, "app.bsky.feed.post", &other).is_err());
}

#[test]
fn builds_threadgate_records_for_reply_restrictions() {
    let following =
        serde_json::to_value(build_threadgate_record(POST_URI, "following").unwrap()).unwrap();
    assert_eq!(following["$type"], "app.bsky.feed.threadgate");
    assert_eq!(following["post"], POST_URI);
    assert_eq!(
        following["allow"][0]["$type"],
        "app.bsky.feed.threadgate#followingRule"
    );
    let mentioned =
        serde_json::to_value(build_threadgate_record(POST_URI, "mentioned").unwrap()).unwrap();
    assert_eq!(
        mentioned["allow"][0]["$type"],
        "app.bsky.feed.threadgate#mentionRule"
    );
    let nobody =
        serde_json::to_value(build_threadgate_record(POST_URI, "nobody").unwrap()).unwrap();
    assert_eq!(nobody["allow"], serde_json::json!([]));
    let everyone =
        serde_json::to_value(build_threadgate_record(POST_URI, "everyone").unwrap()).unwrap();
    assert!(everyone.get("allow").is_none());
    assert!(build_threadgate_record(POST_URI, "invalid").is_err());
}

#[test]
fn resolves_standard_site_link_card_references() {
    let html = r#"
        <html><head>
        <meta property="og:title" content="A post">
        <link rel="site.standard.document" href="at://did:plc:alice/site.standard.document/1">
        <link rel="alternate" href="https://example.com">
        </head></html>
    "#;
    assert_eq!(
        extract_standard_site_uris(html),
        vec!["at://did:plc:alice/site.standard.document/1"]
    );

    let response = serde_json::json!({
        "view": {
            "external": {
                "associatedRefs": [{
                    "uri": "at://did:plc:alice/site.standard.document/1",
                    "cid": POST_CID
                }]
            }
        }
    });
    let refs = parse_associated_refs(&response);
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].uri, "at://did:plc:alice/site.standard.document/1");

    let payload = associated_refs_payload(&[
        refs[0].clone(),
        LinkAssociatedRef {
            uri: "https://example.com".into(),
            cid: POST_CID.into(),
        },
    ]);
    assert_eq!(payload.len(), 1);
    assert_eq!(payload[0]["cid"], POST_CID);
}

#[test]
fn validates_post_languages() {
    let langs = validate_langs(Some(&["ja".into(), "en".into(), "ja".into()])).unwrap();
    assert_eq!(langs, vec!["ja".to_string(), "en".to_string()]);
    assert_eq!(validate_langs(None).unwrap(), Vec::<String>::new());
    assert!(validate_langs(Some(&["bad lang".into()])).is_err());
}
