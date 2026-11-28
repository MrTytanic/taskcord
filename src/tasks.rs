use crate::buttons::{
    create_complete_button, create_delete_button, create_reopen_button, create_repost_button,
};

use serenity::all::{
    Context, CreateEmbed, CreateEmbedAuthor, CreateMessage, EditMessage, Embed, Message,
    MessageType,
};

const TASK_TITLE: &str = "New Task";
const COMPLETED_TASK_TITLE: &str = "Completed Task";
const TASK_COLOR: u32 = 0x1E293B;
const COMPLETED_TASK_COLOR: u32 = 0x34D399;
const MAX_TASK_LENGTH: usize = 4092;

pub async fn create_task(ctx: &Context, msg: &Message) {
    if !is_supported_message(msg) {
        return;
    }

    let author = CreateEmbedAuthor::new(&msg.author.name).icon_url(msg.author.face());

    let embed = CreateEmbed::new()
        .title(TASK_TITLE)
        .author(author)
        .description(&msg.content)
        .timestamp(msg.timestamp)
        .color(TASK_COLOR);

    let message = create_task_message(embed);

    match msg.channel_id.send_message(&ctx.http, message).await {
        Ok(created_task) => {
            if let Err(error) = msg.delete(&ctx.http).await {
                println!("Failed to delete original message {}: {}", msg.id, error);
                println!(
                    "Preserving created task {} to prevent potential data loss",
                    created_task.id
                );
            }
        }
        Err(error) => {
            println!("Failed to create task from message {}: {}", msg.id, error);
        }
    }
}

pub async fn complete_task(ctx: &Context, message: &mut Message) {
    let Some(mut latest_message) = fetch_latest_task(ctx, message).await else {
        return;
    };

    let Some(embed) = get_task_embed(ctx, &latest_message) else {
        return;
    };

    if embed.title.as_deref() != Some(TASK_TITLE) {
        return;
    }

    let Some(description) = &embed.description else {
        return;
    };

    if description.encode_utf16().count() > MAX_TASK_LENGTH {
        return;
    }

    let completed_description = format!("~~{}~~", description);

    let completed_embed = CreateEmbed::from(embed.clone())
        .description(completed_description)
        .title(COMPLETED_TASK_TITLE)
        .color(COMPLETED_TASK_COLOR);

    let edited_message = EditMessage::new()
        .embed(completed_embed)
        .button(create_reopen_button())
        .button(create_delete_button());

    if let Err(error) = latest_message.edit(&ctx.http, edited_message).await {
        println!("Failed to complete task {}: {}", message.id, error);
    }
}

pub async fn reopen_task(ctx: &Context, message: &mut Message) {
    let Some(mut latest_message) = fetch_latest_task(ctx, message).await else {
        return;
    };

    let Some(embed) = get_task_embed(ctx, &latest_message) else {
        return;
    };

    if embed.title.as_deref() != Some(COMPLETED_TASK_TITLE) {
        return;
    }

    let Some(description) = &embed.description else {
        return;
    };

    let Some(original_description) = description
        .strip_prefix("~~")
        .and_then(|s| s.strip_suffix("~~"))
    else {
        return;
    };

    let reopened_embed = CreateEmbed::from(embed.clone())
        .description(original_description)
        .title(TASK_TITLE)
        .color(TASK_COLOR);

    let edited_message = EditMessage::new()
        .embed(reopened_embed)
        .button(create_complete_button())
        .button(create_repost_button())
        .button(create_delete_button());

    if let Err(error) = latest_message.edit(&ctx.http, edited_message).await {
        println!("Failed to reopen task {}: {}", message.id, error);
    }
}

pub async fn repost_task(ctx: &Context, message: &Message) {
    let Some(latest_message) = fetch_latest_task(ctx, message).await else {
        return;
    };

    let Some(embed) = get_task_embed(ctx, &latest_message) else {
        return;
    };

    if embed.title.as_deref() != Some(TASK_TITLE) {
        return;
    }

    let reposted_embed = CreateEmbed::from(embed.clone());
    let reposted_message = create_task_message(reposted_embed);

    match latest_message
        .channel_id
        .send_message(&ctx.http, reposted_message)
        .await
    {
        Ok(reposted_task) => {
            if let Err(error) = latest_message.delete(&ctx.http).await {
                println!("Failed to delete original task {}: {}", message.id, error);
                println!(
                    "Preserving reposted task {} to prevent potential data loss",
                    reposted_task.id
                );
            }
        }
        Err(error) => {
            println!("Failed to repost task {}: {}", message.id, error);
        }
    }
}

pub async fn delete_task(ctx: &Context, message: &Message) {
    let Some(latest_message) = fetch_latest_task(ctx, message).await else {
        return;
    };

    if get_task_embed(ctx, &latest_message).is_none() {
        return;
    }

    if let Err(error) = latest_message.delete(&ctx.http).await {
        println!("Failed to delete task {}: {}", message.id, error);
    }
}

pub fn is_supported_message(msg: &Message) -> bool {
    !msg.author.bot
        && msg.webhook_id.is_none()
        && msg.guild_id.is_some()
        && msg.kind == MessageType::Regular
        && !msg.content.trim().is_empty()
        && msg.attachments.is_empty()
        && msg.sticker_items.is_empty()
        && msg.poll.is_none()
        && msg.message_snapshots.is_empty()
        && msg.content.encode_utf16().count() <= MAX_TASK_LENGTH
}

fn get_task_embed<'a>(ctx: &Context, message: &'a Message) -> Option<&'a Embed> {
    if message.author.id
        != ctx
            .http
            .application_id()
            .map(|id| serenity::all::UserId::new(id.get()))?
    {
        return None;
    }

    if message.webhook_id.is_some() || message.embeds.len() != 1 {
        return None;
    }

    let embed = message.embeds.first()?;

    match embed.title.as_deref() {
        Some(TASK_TITLE) | Some(COMPLETED_TASK_TITLE) => {}
        _ => return None,
    }

    let description = embed.description.as_deref()?;

    if description.trim().is_empty() {
        return None;
    }

    Some(embed)
}

async fn fetch_latest_task(ctx: &Context, message: &Message) -> Option<Message> {
    if get_task_embed(ctx, message).is_none() {
        return None;
    }

    match message.channel_id.message(&ctx.http, message.id).await {
        Ok(latest_message) => Some(latest_message),
        Err(error) => {
            println!("Failed to retrieve task {}: {}", message.id, error);
            None
        }
    }
}

fn create_task_message(embed: CreateEmbed) -> CreateMessage {
    CreateMessage::new()
        .embed(embed)
        .button(create_complete_button())
        .button(create_repost_button())
        .button(create_delete_button())
}
