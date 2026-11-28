use serenity::Client;
use serenity::all::{
    Context, CreateEmbed, CreateEmbedAuthor, CreateInteractionResponse, CreateMessage, EditMessage,
    EventHandler, GatewayIntents, Interaction, Message, Ready, async_trait,
};
use std::env;

mod buttons;
use buttons::{
    create_complete_button, create_delete_button, create_reopen_button, create_repost_button,
};
struct Handler;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let token = env::var("DISCORD_TOKEN").expect("Missing environment variable DISCORD_TOKEN");

    let intents =
        GatewayIntents::GUILDS | GatewayIntents::GUILD_MESSAGES | GatewayIntents::MESSAGE_CONTENT;
    let mut client = Client::builder(token, intents)
        .event_handler(Handler)
        .await
        .expect("Failed to initialize Discord client.");
    client.start().await.expect("Failed to connect.");
}

#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, _ctx: Context, ready: Ready) {
        println!("{} Connected to Discord", ready.user.name);
    }

    async fn message(&self, ctx: Context, msg: Message) {
        if msg.author.bot || msg.channel_id.get() != 1575944052594053382 {
            return;
        }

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

    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        if let Interaction::Component(mut component) = interaction {
            // Acknowledge interaction
            if let Err(error) = component
                .create_response(&ctx.http, CreateInteractionResponse::Acknowledge)
                .await
            {
                println!("Failed to acknowledge task message: {}", error);
                return;
            }

            match component.data.custom_id.as_str() {
                "task_complete" => {
                    if let Some(embed) = component.message.embeds.first() {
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

                            if let Err(error) =
                                component.message.edit(&ctx.http, edited_message).await
                            {
                                println!("Failed to mark task as completed: {}", error);
                                return;
                            }
                        }
                    }
                }
                "task_reopen" => {
                    if let Some(embed) = component.message.embeds.first() {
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

                                if let Err(error) =
                                    component.message.edit(&ctx.http, edited_message).await
                                {
                                    println!("Failed to reopen task: {}", error);
                                    return;
                                }
                            }
                        }
                    }
                }
                "task_repost" => {
                    if let Some(embed) = component.message.embeds.first() {
                        if embed.title.as_deref() != Some("New Task") {
                            return;
                        }

                        let reposted_embed = CreateEmbed::from(embed.clone());

                        let reposted_message = CreateMessage::new()
                            .embed(reposted_embed)
                            .button(create_complete_button())
                            .button(create_repost_button())
                            .button(create_delete_button());

                        if let Err(error) = component
                            .channel_id
                            .send_message(&ctx.http, reposted_message)
                            .await
                        {
                            println!("Unable to repost task: {}", error);
                        } else {
                            if let Err(error) = component.message.delete(&ctx.http).await {
                                println!("Failed to delete original task: {}", error);
                            }
                        }
                    }
                }
                "task_delete" => {
                    if let Err(error) = component.message.delete(&ctx.http).await {
                        println!("Failed to delete task: {}", error);
                    }
                }
                _ => println!("Interaction Unknown"),
            }
        }
    }
}
