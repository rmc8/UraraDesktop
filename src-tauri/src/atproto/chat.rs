use std::collections::HashSet;
use std::str::FromStr;

use atrium_api::chat::bsky::actor::defs::ProfileViewBasic;
use atrium_api::chat::bsky::convo::defs::{
    ConvoView, ConvoViewKindRefs, ConvoViewLastMessageRefs, MessageInputData, MessageView,
};
use atrium_api::chat::bsky::convo::{
    accept_convo, add_reaction, get_convo_for_members, get_convo_members, get_messages,
    get_unread_counts, leave_convo, list_convos, mute_convo, remove_reaction, send_message,
    unmute_convo, update_read,
};
use atrium_api::chat::bsky::group::{add_members, create_group, edit_group, remove_members};
use atrium_api::types::string::Did;
use atrium_api::types::{Object, Union};
use serde::Serialize;

use crate::atproto::timeline::is_http_url;
use crate::atproto::viewer::ViewerAgent;
use crate::error::AppError;

/// Map a chat XRPC error message to a code-specific [`AppError`] when the
/// server error name is known, otherwise keep the generic chat error.
fn chat_error(error: String) -> AppError {
    if error.contains("NotFollowedBySender") {
        AppError::ChatNotFollowedBySender(error)
    } else if error.contains("MessagesDisabled") {
        AppError::ChatMessagesDisabled(error)
    } else if error.contains("BlockedActor") {
        AppError::ChatBlockedActor(error)
    } else if error.contains("BlockedSubject") {
        AppError::ChatBlockedSubject(error)
    } else if error.contains("RecipientNotFound") {
        AppError::ChatRecipientNotFound(error)
    } else if error.contains("AccountSuspended") {
        AppError::ChatAccountSuspended(error)
    } else {
        AppError::Chat(error)
    }
}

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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_count: Option<i64>,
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

/// One reaction on a chat message.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatReaction {
    pub value: String,
    pub sender_did: String,
    pub created_at: String,
}

/// One message in a conversation.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub id: String,
    pub sender_did: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_name: Option<String>,
    pub text: String,
    pub sent_at: String,
    pub reactions: Vec<ChatReaction>,
}

/// One page of conversation messages.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MessagePage {
    pub messages: Vec<ChatMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

/// One page of conversation members.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMemberPage {
    pub members: Vec<ChatMember>,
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

fn map_reactions(
    reactions: Option<Vec<atrium_api::chat::bsky::convo::defs::ReactionView>>,
) -> Vec<ChatReaction> {
    reactions
        .unwrap_or_default()
        .into_iter()
        .map(|reaction| {
            let Object { data: reaction, .. } = reaction;
            let Object { data: sender, .. } = reaction.sender;
            ChatReaction {
                value: reaction.value,
                sender_did: sender.did.as_str().to_string(),
                created_at: reaction.created_at.as_str().to_string(),
            }
        })
        .collect()
}

fn map_message_view_with_name(message: MessageView, sender_name: Option<String>) -> ChatMessage {
    let Object { data: message, .. } = message;
    let Object { data: sender, .. } = message.sender;
    ChatMessage {
        id: message.id,
        sender_did: sender.did.as_str().to_string(),
        sender_name,
        text: message.text,
        sent_at: message.sent_at.as_str().to_string(),
        reactions: map_reactions(message.reactions),
    }
}

fn map_message_view(message: MessageView) -> ChatMessage {
    map_message_view_with_name(message, None)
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
    let members: Vec<ChatMember> = convo.members.into_iter().map(map_member).collect();
    let (kind, name, member_count) = match convo.kind {
        Some(Union::Refs(ConvoViewKindRefs::GroupConvo(group))) => (
            Some("group".to_string()),
            Some(group.name.clone()),
            Some(group.member_count),
        ),
        _ => (Some("direct".to_string()), None, Some(members.len() as i64)),
    };
    ConvoSummary {
        id: convo.id,
        kind,
        name,
        member_count,
        members,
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
    let output = agent.list_convos(params.into()).await.map_err(chat_error)?;
    Ok(ConvoPage {
        convos: output.convos.into_iter().map(map_convo).collect(),
        cursor: output.cursor,
    })
}

/// Fetch a page of incoming message requests.
///
/// # Errors
///
/// Returns [`AppError::Chat`] when the request fails.
pub async fn fetch_convo_requests(
    agent: &ViewerAgent,
    cursor: Option<String>,
) -> Result<ConvoPage, AppError> {
    let params = list_convos::ParametersData {
        cursor,
        kind: None,
        limit: None,
        lock_status: None,
        read_state: None,
        status: Some("request".to_string()),
    };
    let output = agent.list_convos(params.into()).await.map_err(chat_error)?;
    Ok(ConvoPage {
        convos: output.convos.into_iter().map(map_convo).collect(),
        cursor: output.cursor,
    })
}

/// Accept an incoming message request.
///
/// # Errors
///
/// Returns [`AppError::Chat`] when the conversation id is invalid or the request fails.
pub async fn accept_message_request(agent: &ViewerAgent, convo_id: &str) -> Result<(), AppError> {
    let convo_id = validate_convo_id(convo_id).map_err(AppError::Chat)?;
    let input = accept_convo::InputData { convo_id };
    agent.accept_convo(input.into()).await.map_err(chat_error)?;
    Ok(())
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
        .map_err(chat_error)?;
    let names: std::collections::HashMap<String, String> = output
        .related_profiles
        .unwrap_or_default()
        .into_iter()
        .map(map_member)
        .map(|member| {
            let label = member
                .display_name
                .clone()
                .filter(|name| !name.trim().is_empty())
                .unwrap_or_else(|| member.handle.clone());
            (member.did, label)
        })
        .collect();
    let messages: Vec<ChatMessage> = output
        .messages
        .into_iter()
        .filter_map(|item| match item {
            Union::Refs(get_messages::OutputMessagesItem::ChatBskyConvoDefsMessageView(view)) => {
                let view = *view;
                let sender_did = view.data.sender.data.did.as_str().to_string();
                let name = names.get(&sender_did).cloned();
                Some(map_message_view_with_name(view, name))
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
    let output = agent.send_message(input.into()).await.map_err(chat_error)?;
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
    let output = agent.update_read(input.into()).await.map_err(chat_error)?;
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
        .map_err(chat_error)?;
    Ok(map_convo(output.convo))
}

/// Fetch unread conversation counts.
///
/// # Errors
///
/// Returns [`AppError::Chat`] when the request fails.
pub async fn fetch_chat_unread_counts(agent: &ViewerAgent) -> Result<ChatUnreadCounts, AppError> {
    let params = get_unread_counts::ParametersData {
        include_group_chats: Some(true),
    };
    let output = agent
        .get_convo_unread_counts(params.into())
        .await
        .map_err(chat_error)?;
    Ok(ChatUnreadCounts {
        unread_accepted_convos: output.unread_accepted_convos,
        unread_request_convos: output.unread_request_convos,
    })
}

fn validate_reaction_value(value: &str) -> Result<String, String> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > 16 {
        return Err("invalid reaction value".into());
    }
    Ok(value.to_string())
}

fn validate_group_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 500 {
        return Err("invalid group name".into());
    }
    Ok(name.to_string())
}

async fn resolve_member_did(agent: &ViewerAgent, member: &str) -> Result<Did, AppError> {
    let member = member.trim().trim_start_matches('@');
    if member.is_empty() {
        return Err(AppError::Chat("invalid member".into()));
    }
    if let Ok(did) = Did::from_str(member) {
        return Ok(did);
    }
    agent
        .resolve_handle(member)
        .await
        .map_err(|_| AppError::Chat(format!("could not resolve {member}")))
}

async fn resolve_member_dids(
    agent: &ViewerAgent,
    members: &[String],
) -> Result<Vec<Did>, AppError> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for member in members {
        let did = resolve_member_did(agent, member).await?;
        if seen.insert(did.as_str().to_string()) {
            result.push(did);
        }
    }
    if result.is_empty() {
        return Err(AppError::Chat("no group members".into()));
    }
    Ok(result)
}

/// Add a reaction to a message and return the updated message.
///
/// # Errors
///
/// Returns [`AppError::Chat`] when the reaction is invalid or the request fails.
pub async fn add_message_reaction(
    agent: &ViewerAgent,
    convo_id: &str,
    message_id: &str,
    value: &str,
) -> Result<ChatMessage, AppError> {
    let input = add_reaction::InputData {
        convo_id: validate_convo_id(convo_id).map_err(AppError::Chat)?,
        message_id: message_id.trim().to_string(),
        value: validate_reaction_value(value).map_err(AppError::Chat)?,
    };
    let output = agent.add_reaction(input.into()).await.map_err(chat_error)?;
    Ok(map_message_view(output))
}

/// Remove a reaction from a message and return the updated message.
///
/// # Errors
///
/// Returns [`AppError::Chat`] when the reaction is invalid or the request fails.
pub async fn remove_message_reaction(
    agent: &ViewerAgent,
    convo_id: &str,
    message_id: &str,
    value: &str,
) -> Result<ChatMessage, AppError> {
    let input = remove_reaction::InputData {
        convo_id: validate_convo_id(convo_id).map_err(AppError::Chat)?,
        message_id: message_id.trim().to_string(),
        value: validate_reaction_value(value).map_err(AppError::Chat)?,
    };
    let output = agent
        .remove_reaction(input.into())
        .await
        .map_err(chat_error)?;
    Ok(map_message_view(output))
}

/// Create a group conversation with the active account as owner.
///
/// # Errors
///
/// Returns [`AppError::Chat`] when the name or members are invalid or the request fails.
pub async fn create_group_chat(
    agent: &ViewerAgent,
    name: &str,
    members: &[String],
) -> Result<ConvoSummary, AppError> {
    let input = create_group::InputData {
        name: validate_group_name(name).map_err(AppError::Chat)?,
        members: resolve_member_dids(agent, members).await?,
    };
    let output = agent.create_group(input.into()).await.map_err(chat_error)?;
    Ok(map_convo(output.convo))
}

/// List members of a group conversation.
///
/// # Errors
///
/// Returns [`AppError::Chat`] when the conversation id is invalid or the request fails.
pub async fn fetch_convo_members(
    agent: &ViewerAgent,
    convo_id: &str,
    cursor: Option<String>,
) -> Result<ChatMemberPage, AppError> {
    let params = get_convo_members::ParametersData {
        convo_id: validate_convo_id(convo_id).map_err(AppError::Chat)?,
        cursor,
        limit: None,
    };
    let output = agent
        .get_convo_members(params.into())
        .await
        .map_err(chat_error)?;
    Ok(ChatMemberPage {
        members: output.members.into_iter().map(map_member).collect(),
        cursor: output.cursor,
    })
}

/// Add members to a group conversation.
///
/// # Errors
///
/// Returns [`AppError::Chat`] when the members are invalid or the request fails.
pub async fn add_group_chat_members(
    agent: &ViewerAgent,
    convo_id: &str,
    members: &[String],
) -> Result<ConvoSummary, AppError> {
    let input = add_members::InputData {
        convo_id: validate_convo_id(convo_id).map_err(AppError::Chat)?,
        members: resolve_member_dids(agent, members).await?,
    };
    let output = agent
        .add_group_members(input.into())
        .await
        .map_err(chat_error)?;
    Ok(map_convo(output.convo))
}

/// Remove a member from a group conversation.
///
/// # Errors
///
/// Returns [`AppError::Chat`] when the member is invalid or the request fails.
pub async fn remove_group_chat_member(
    agent: &ViewerAgent,
    convo_id: &str,
    member: &str,
) -> Result<ConvoSummary, AppError> {
    let input = remove_members::InputData {
        convo_id: validate_convo_id(convo_id).map_err(AppError::Chat)?,
        members: vec![resolve_member_did(agent, member).await?],
    };
    let output = agent
        .remove_group_members(input.into())
        .await
        .map_err(chat_error)?;
    Ok(map_convo(output.convo))
}

/// Rename a group conversation.
///
/// # Errors
///
/// Returns [`AppError::Chat`] when the name is invalid or the request fails.
pub async fn rename_group_chat(
    agent: &ViewerAgent,
    convo_id: &str,
    name: &str,
) -> Result<ConvoSummary, AppError> {
    let input = edit_group::InputData {
        convo_id: validate_convo_id(convo_id).map_err(AppError::Chat)?,
        name: validate_group_name(name).map_err(AppError::Chat)?,
    };
    let output = agent.edit_group(input.into()).await.map_err(chat_error)?;
    Ok(map_convo(output.convo))
}

/// Mute or unmute notifications for a conversation.
///
/// # Errors
///
/// Returns [`AppError::Chat`] when the conversation id is invalid or the request fails.
pub async fn set_convo_muted(
    agent: &ViewerAgent,
    convo_id: &str,
    muted: bool,
) -> Result<ConvoSummary, AppError> {
    let convo_id = validate_convo_id(convo_id).map_err(AppError::Chat)?;
    let convo = if muted {
        let input = mute_convo::InputData { convo_id };
        agent
            .mute_convo(input.into())
            .await
            .map_err(chat_error)?
            .convo
    } else {
        let input = unmute_convo::InputData { convo_id };
        agent
            .unmute_convo(input.into())
            .await
            .map_err(chat_error)?
            .convo
    };
    Ok(map_convo(convo))
}

/// Leave a conversation.
///
/// # Errors
///
/// Returns [`AppError::Chat`] when the conversation id is invalid or the request fails.
pub async fn leave_chat_convo(agent: &ViewerAgent, convo_id: &str) -> Result<(), AppError> {
    let input = leave_convo::InputData {
        convo_id: validate_convo_id(convo_id).map_err(AppError::Chat)?,
    };
    agent.leave_convo(input.into()).await.map_err(chat_error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_known_chat_xrpc_errors() {
        let cases = [
            ("NotFollowedBySender", "chatNotFollowedBySender"),
            ("MessagesDisabled", "chatMessagesDisabled"),
            ("BlockedActor", "chatBlockedActor"),
            ("BlockedSubject", "chatBlockedSubject"),
            ("RecipientNotFound", "chatRecipientNotFound"),
            ("AccountSuspended", "chatAccountSuspended"),
        ];
        for (name, code) in cases {
            let error = chat_error(format!("xrpc response error: 400 {name}: detail"));
            assert_eq!(error.code(), code);
        }
        let generic = chat_error("xrpc response error: 500 InternalServerError".into());
        assert_eq!(generic.code(), "chat");
    }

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
    fn maps_reactions_and_group_convo_kind() {
        let message: MessageView = serde_json::from_value(serde_json::json!({
            "$type": "chat.bsky.convo.defs#messageView",
            "id": "m1",
            "rev": "rev-m1",
            "sender": { "did": "did:plc:alice" },
            "text": "Hi",
            "sentAt": "2026-01-01T00:00:00.000Z",
            "reactions": [{
                "value": "👍",
                "sender": { "did": "did:plc:bob" },
                "createdAt": "2026-01-01T00:00:01.000Z"
            }]
        }))
        .unwrap();
        let mapped = map_message_view(message);
        assert_eq!(mapped.reactions.len(), 1);
        assert_eq!(mapped.reactions[0].value, "👍");
        assert_eq!(mapped.reactions[0].sender_did, "did:plc:bob");
        assert_eq!(mapped.reactions[0].created_at, "2026-01-01T00:00:01.000Z");

        let convo: ConvoView = serde_json::from_value(serde_json::json!({
            "id": "group-1",
            "rev": "rev-1",
            "members": [{"did": "did:plc:alice", "handle": "alice.test"}],
            "muted": false,
            "unreadCount": 0,
            "kind": {
                "$type": "chat.bsky.convo.defs#groupConvo",
                "name": "Team",
                "memberCount": 5,
                "memberLimit": 50,
                "createdAt": "2026-01-01T00:00:00.000Z",
                "lockStatus": "unlocked",
                "lockStatusModerationOverride": false
            }
        }))
        .unwrap();
        let summary = map_convo(convo);
        assert_eq!(summary.kind.as_deref(), Some("group"));
        assert_eq!(summary.name.as_deref(), Some("Team"));
        assert_eq!(summary.member_count, Some(5));
    }

    #[test]
    fn validates_reactions_and_group_names() {
        assert_eq!(validate_reaction_value(" 👍 ").unwrap(), "👍");
        assert!(validate_reaction_value("   ").is_err());
        assert!(validate_reaction_value(&"x".repeat(17)).is_err());
        assert_eq!(validate_group_name(" Team ").unwrap(), "Team");
        assert!(validate_group_name("   ").is_err());
        assert!(validate_group_name(&"x".repeat(501)).is_err());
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
