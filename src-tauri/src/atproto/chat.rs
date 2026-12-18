use std::str::FromStr;

use atrium_api::chat::bsky::actor::defs::ProfileViewBasic;
use atrium_api::chat::bsky::convo::defs::{
    ConvoView, ConvoViewLastMessageRefs, MessageInputData, MessageView,
};
use atrium_api::chat::bsky::convo::{
    get_convo_for_members, get_messages, get_unread_counts, list_convos, send_message, update_read,
};
use atrium_api::types::string::Did;
use atrium_api::types::{Object, Union};
use serde::Serialize;

use crate::atproto::timeline::is_http_url;
use crate::atproto::viewer::ViewerAgent;
use crate::error::AppError;

/// A conversation member shown in the chat list and message rows.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMember {
    pub did: String,
    pub handle: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
}

/// One conversation row in the chat list.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvoSummary {
    pub id: String,
    pub members: Vec<ChatMember>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_sent_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_sender_did: Option<String>,
    pub unread_count: i64,
    pub muted: bool,
}

/// One page of conversations.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvoPage {
    pub convos: Vec<ConvoSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

/// One message in a conversation.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub id: String,
    pub sender_did: String,
    pub text: String,
    pub sent_at: String,
}

/// One page of conversation messages.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MessagePage {
    pub messages: Vec<ChatMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

/// Unread conversation counts for the active account.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatUnreadCounts {
    pub unread_accepted_convos: i64,
    pub unread_request_convos: i64,
}

fn map_member(profile: ProfileViewBasic) -> ChatMember {
    let Object { data: profile, .. } = profile;
    ChatMember {
        did: profile.did.as_str().to_string(),
        handle: profile.handle.as_str().to_string(),
        display_name: profile.display_name,
        avatar: profile.avatar.filter(|url| is_http_url(url)),
    }
}

fn map_message_view(message: MessageView) -> ChatMessage {
    let Object { data: message, .. } = message;
    let Object { data: sender, .. } = message.sender;
    ChatMessage {
        id: message.id,
        sender_did: sender.did.as_str().to_string(),
        text: message.text,
        sent_at: message.sent_at.as_str().to_string(),
    }
}

fn map_convo(convo: ConvoView) -> ConvoSummary {
    let Object { data: convo, .. } = convo;
    let (last_text, last_sent_at, last_sender_did) = match convo.last_message {
        Some(Union::Refs(ConvoViewLastMessageRefs::MessageView(view))) => {
            let Object { data: message, .. } = *view;
            let Object { data: sender, .. } = message.sender;
            (
                Some(message.text),
                Some(message.sent_at.as_str().to_string()),
                Some(sender.did.as_str().to_string()),
            )
        }
        _ => (None, None, None),
    };
    ConvoSummary {
        id: convo.id,
        members: convo.members.into_iter().map(map_member).collect(),
        last_text,
        last_sent_at,
        last_sender_did,
        unread_count: convo.unread_count,
        muted: convo.muted,
    }
}

fn validate_convo_id(convo_id: &str) -> Result<String, String> {
    let convo_id = convo_id.trim();
    if convo_id.is_empty() || convo_id.len() > 256 {
        return Err("invalid conversation id".into());
    }
    if convo_id
        .chars()
        .any(|c| c.is_whitespace() || c.is_control())
    {
        return Err("invalid conversation id".into());
    }
    Ok(convo_id.to_string())
}

/// List conversations for the active account.
///
/// # Errors
///
/// Returns [`AppError::Chat`] when the request fails.
pub async fn fetch_convos(
    agent: &ViewerAgent,
    cursor: Option<String>,
) -> Result<ConvoPage, AppError> {
    let params = list_convos::ParametersData {
        cursor,
        kind: None,
        limit: None,
        lock_status: None,
        read_state: None,
        status: None,
    };
    let output = agent
        .list_convos(params.into())
        .await
        .map_err(AppError::Chat)?;
    Ok(ConvoPage {
        convos: output.convos.into_iter().map(map_convo).collect(),
        cursor: output.cursor,
    })
}

/// Fetch a page of messages for one conversation.
///
/// # Errors
///
/// Returns [`AppError::Chat`] when the conversation id is invalid or the request fails.
pub async fn fetch_messages(
    agent: &ViewerAgent,
    convo_id: &str,
    cursor: Option<String>,
) -> Result<MessagePage, AppError> {
    let convo_id = validate_convo_id(convo_id).map_err(AppError::Chat)?;
    let params = get_messages::ParametersData {
        convo_id,
        cursor,
        limit: None,
    };
    let output = agent
        .get_messages(params.into())
        .await
        .map_err(AppError::Chat)?;
    let messages: Vec<ChatMessage> = output
        .messages
        .into_iter()
        .filter_map(|item| match item {
            Union::Refs(get_messages::OutputMessagesItem::ChatBskyConvoDefsMessageView(view)) => {
                Some(map_message_view(*view))
            }
            _ => None,
        })
        .collect();
    Ok(MessagePage {
        messages,
        cursor: output.cursor,
    })
}

/// Send a text message to a conversation.
///
/// # Errors
///
/// Returns [`AppError::Chat`] when the message is empty or the request fails.
pub async fn send_chat_message(
    agent: &ViewerAgent,
    convo_id: &str,
    text: &str,
) -> Result<ChatMessage, AppError> {
    let convo_id = validate_convo_id(convo_id).map_err(AppError::Chat)?;
    let text = text.trim();
    if text.is_empty() {
        return Err(AppError::Chat("message is empty".into()));
    }
    let message = MessageInputData {
        embed: None,
        facets: None,
        reply_to: None,
        text: text.to_string(),
    };
    let input = send_message::InputData {
        convo_id,
        message: message.into(),
    };
    let output = agent
        .send_message(input.into())
        .await
        .map_err(AppError::Chat)?;
    Ok(map_message_view(output))
}

/// Mark a conversation as read up to an optional message id.
///
/// # Errors
///
/// Returns [`AppError::Chat`] when the request fails.
pub async fn mark_convo_read(
    agent: &ViewerAgent,
    convo_id: &str,
    message_id: Option<String>,
) -> Result<ConvoSummary, AppError> {
    let convo_id = validate_convo_id(convo_id).map_err(AppError::Chat)?;
    let input = update_read::InputData {
        convo_id,
        message_id: message_id.filter(|id| !id.trim().is_empty()),
    };
    let output = agent
        .update_read(input.into())
        .await
        .map_err(AppError::Chat)?;
    Ok(map_convo(output.convo))
}

/// Get or create a direct conversation with another account.
///
/// # Errors
///
/// Returns [`AppError::Chat`] when the member DID is invalid or the request fails.
pub async fn fetch_convo_for_member(
    agent: &ViewerAgent,
    member: &str,
) -> Result<ConvoSummary, AppError> {
    let did =
        Did::from_str(member.trim()).map_err(|_| AppError::Chat("invalid member DID".into()))?;
    let params = get_convo_for_members::ParametersData { members: vec![did] };
    let output = agent
        .get_convo_for_members(params.into())
        .await
        .map_err(AppError::Chat)?;
    Ok(map_convo(output.convo))
}

/// Fetch unread conversation counts.
///
/// # Errors
///
/// Returns [`AppError::Chat`] when the request fails.
pub async fn fetch_chat_unread_counts(agent: &ViewerAgent) -> Result<ChatUnreadCounts, AppError> {
    let params = get_unread_counts::ParametersData {
        include_group_chats: None,
    };
    let output = agent
        .get_convo_unread_counts(params.into())
        .await
        .map_err(AppError::Chat)?;
    Ok(ChatUnreadCounts {
        unread_accepted_convos: output.unread_accepted_convos,
        unread_request_convos: output.unread_request_convos,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_convo_members_last_message_and_unread_count() {
        let convo: ConvoView = serde_json::from_value(serde_json::json!({
            "id": "convo-1",
            "rev": "rev-1",
            "members": [{
                "did": "did:plc:alice",
                "handle": "alice.test",
                "displayName": "Alice",
                "avatar": "javascript:alert(1)"
            }],
            "muted": false,
            "unreadCount": 2,
            "lastMessage": {
                "$type": "chat.bsky.convo.defs#messageView",
                "id": "m1",
                "rev": "rev-m1",
                "sender": { "did": "did:plc:alice" },
                "text": "Hello",
                "sentAt": "2026-01-01T00:00:00.000Z"
            }
        }))
        .unwrap();

        let summary = map_convo(convo);
        assert_eq!(summary.id, "convo-1");
        assert_eq!(summary.members.len(), 1);
        assert_eq!(summary.members[0].avatar, None);
        assert_eq!(summary.last_text.as_deref(), Some("Hello"));
        assert_eq!(summary.last_sender_did.as_deref(), Some("did:plc:alice"));
        assert_eq!(summary.unread_count, 2);
    }

    #[test]
    fn maps_message_views_and_skips_deleted_entries() {
        let output: get_messages::OutputData = serde_json::from_value(serde_json::json!({
            "cursor": "next",
            "messages": [{
                "$type": "chat.bsky.convo.defs#messageView",
                "id": "m1",
                "rev": "rev-m1",
                "sender": { "did": "did:plc:alice" },
                "text": "Hi",
                "sentAt": "2026-01-01T00:00:00.000Z"
            }, {
                "$type": "chat.bsky.convo.defs#deletedMessageView",
                "id": "m2",
                "rev": "rev-m2",
                "sender": { "did": "did:plc:alice" },
                "sentAt": "2026-01-01T00:00:01.000Z"
            }]
        }))
        .unwrap();
        let messages: Vec<ChatMessage> = output
            .messages
            .into_iter()
            .filter_map(|item| match item {
                Union::Refs(get_messages::OutputMessagesItem::ChatBskyConvoDefsMessageView(
                    view,
                )) => Some(map_message_view(*view)),
                _ => None,
            })
            .collect();
        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0].text, "Hi");
        assert_eq!(messages[0].sender_did, "did:plc:alice");
    }

    #[test]
    fn validates_convo_ids_and_member_dids() {
        assert_eq!(
            validate_convo_id(" convo-1 ").unwrap(),
            "convo-1".to_string()
        );
        assert!(validate_convo_id("   ").is_err());
        assert!(validate_convo_id("bad convo").is_err());
        assert!(Did::from_str("not-a-did").is_err());
        assert!(Did::from_str("did:plc:alice").is_ok());
    }
}
