use crate::buttons::{
    create_complete_button, create_delete_button, create_reopen_button, create_repost_button,
};

use serenity::all::Context;
use serenity::all::CreateEmbed;
use serenity::all::CreateEmbedAuthor;
use serenity::all::CreateMessage;
use serenity::all::EditMessage;
use serenity::all::Message;

pub async fn create_task(ctx: &Context, msg: &Message) {
    let author = CreateEmbedAuthor::new(&msg.author.name).icon_url(msg.author.face());
    let embed = CreateEmbed::new()
        .title("New Task")
        .author(author)
        .description(&msg.content)
        .timestamp(msg.timestamp)
        .color(0x1E293B);

    let message = CreateMessage::new()
        .embed(embed)
        .button(create_complete_button())
        .button(create_repost_button())
        .button(create_delete_button());

    println!("{}", msg.content);

    if let Err(error) = msg.channel_id.send_message(&ctx.http, message).await {
        println!("Failed to send message: {}", error);
    } else {
        if let Err(error) = msg.delete(&ctx.http).await {
            println!("Failed to delete original message: {}", error);
        }
    }
}

pub async fn complete_task(ctx: &Context, message: &mut Message) {
    if let Some(embed) = message.embeds.first() {
        if let Some(description) = &embed.description {
            if embed.title.as_deref() == Some("Completed Task") {
                return;
            }

            let completed_description = format!("~~{}~~", description);
            let completed_embed = CreateEmbed::from(embed.clone())
                .description(completed_description)
                .title("Completed Task");

            let edited_message = EditMessage::new()
                .embed(completed_embed)
                .button(create_reopen_button())
                .button(create_delete_button());

            if let Err(error) = message.edit(&ctx.http, edited_message).await {
                println!("Failed to mark task as completed: {}", error);
                return;
            }
        }
    }
}

pub async fn reopen_task(ctx: &Context, message: &mut Message) {
    if let Some(embed) = message.embeds.first() {
        if let Some(description) = &embed.description {
            if embed.title.as_deref() != Some("Completed Task") {
                return;
            }

            let reopened_description = description
                .strip_prefix("~~")
                .and_then(|s| s.strip_suffix("~~"));

            if let Some(original_description) = reopened_description {
                let reopened_embed = CreateEmbed::from(embed.clone())
                    .description(original_description)
                    .title("New Task");

                let edited_message = EditMessage::new()
                    .embed(reopened_embed)
                    .button(create_complete_button())
                    .button(create_repost_button())
                    .button(create_delete_button());

                if let Err(error) = message.edit(&ctx.http, edited_message).await {
                    println!("Failed to reopen task: {}", error);
                    return;
                }
            }
        }
    }
}

pub async fn repost_task(ctx: &Context, message: &Message) {
    if let Some(embed) = message.embeds.first() {
        if embed.title.as_deref() != Some("New Task") {
            return;
        }

        let reposted_embed = CreateEmbed::from(embed.clone());

        let reposted_message = CreateMessage::new()
            .embed(reposted_embed)
            .button(create_complete_button())
            .button(create_repost_button())
            .button(create_delete_button());

        if let Err(error) = message
            .channel_id
            .send_message(&ctx.http, reposted_message)
            .await
        {
            println!("Unable to repost task: {}", error);
        } else {
            if let Err(error) = message.delete(&ctx.http).await {
                println!("Failed to delete original task: {}", error);
            }
        }
    }
}

pub async fn delete_task(ctx: &Context, message: &Message) {
    if let Err(error) = message.delete(&ctx.http).await {
        println!("Failed to delete task: {}", error);
    }
}
