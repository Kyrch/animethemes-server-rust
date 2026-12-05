use laravel::context;
use laravel::db::Value;
use laravel::model::{Changes, Model};
use serde::Serialize;
use serenity::all::{CreateEmbed, CreateEmbedFooter, CreateMessage};

use crate::jobs::SendDiscordNotificationJob;
use crate::models::auth::User;

const IGNORED_COLUMNS: &[&str] = &["created_at", "updated_at", "deleted_at"];

pub fn created_embed(user: Option<&User>) -> CreateEmbed {
    with_auth_footer(CreateEmbed::new().color(3066993), user)
}

pub fn updated_embed<M: Model + Serialize>(user: Option<&User>, model: &M, changes: &Changes<M>) -> CreateEmbed {
    let mut embed = CreateEmbed::new().color(16776960);
    let serialized = serde_json::to_value(model).ok();

    for change in changes.iter() {
        if IGNORED_COLUMNS.contains(&change.column) {
            continue;
        }

        let visible = serialized.as_ref().and_then(|json| json.get(change.column)).is_some();

        let (old, new) = if visible {
            (attribute_value(&change.old), attribute_value(&change.new))
        } else {
            ("-".to_string(), "-".to_string())
        };

        embed = embed
            .field("Attribute", change.column, true)
            .field("Old", old, true)
            .field("New", new, true);
    }

    with_auth_footer(embed, user)
}

pub fn deleted_embed(user: Option<&User>) -> CreateEmbed {
    with_auth_footer(CreateEmbed::new().color(15158332), user)
}

fn with_auth_footer(embed: CreateEmbed, user: Option<&User>) -> CreateEmbed {
    match user {
        Some(user) => embed.footer(auth_footer(user)),
        None => embed,
    }
}

fn auth_footer(user: &User) -> CreateEmbedFooter {
    CreateEmbedFooter::new(user.name.clone()).icon_url(user.avatar_url().to_string())
}

fn attribute_value(value: &Value<'_>) -> String {
    fn display<T: std::fmt::Display>(value: &Option<T>) -> String {
        match value {
            Some(value) => value.to_string(),
            None => "*(null)*".to_string(),
        }
    }

    match value {
        Value::Text(v) => display(v),
        Value::Boolean(v) => display(v),
        Value::SmallInteger(v) => display(v),
        Value::Integer(v) => display(v),
        Value::BigInteger(v) => display(v),
        Value::UnsignedInteger(v) => display(v),
        Value::Real(v) => display(v),
        Value::Double(v) => display(v),
        Value::Decimal(v) => display(v),
        Value::Date(v) => display(v),
        Value::Time(v) => display(v),
        Value::DateTime(v) => display(v),
        Value::Timestamp(v) => display(v),
        Value::Uuid(v) => display(v),
        Value::Ulid(v) => display(v),
        _ => "(unsupported value)".to_string(),
    }
}

pub trait DiscordNotifiableEvent {
    fn should_send_discord_message(&self) -> bool {
        true
    }

    fn get_discord_channel(&self) -> u64;

    fn get_message(&self, user: Option<&User>) -> CreateMessage;
}

pub async fn dispatch_discord_notification<E: DiscordNotifiableEvent>(event: &E) -> laravel::Result<()> {
    if !event.should_send_discord_message() {
        return Ok(());
    }

    let user = match context::get_hidden::<u64>("actor_id") {
        Some(id) => User::find(id).await?,
        None => None,
    };

    SendDiscordNotificationJob {
        channel_id: event.get_discord_channel(),
        message: serde_json::to_value(event.get_message(user.as_ref()))?,
    }
    .dispatch()
    .await?;

    Ok(())
}
