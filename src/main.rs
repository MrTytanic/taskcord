use serenity::Client;
use serenity::all::ButtonStyle;
use serenity::all::Context;
use serenity::all::CreateButton;
use serenity::all::CreateEmbed;
use serenity::all::CreateEmbedAuthor;
use serenity::all::CreateInteractionResponse;
use serenity::all::CreateMessage;
use serenity::all::EditMessage;
use serenity::all::EventHandler;
use serenity::all::GatewayIntents;
use serenity::all::Interaction;
use serenity::all::Message;
use serenity::all::Ready;
use serenity::all::async_trait;
use std::env;
struct Handler;

#[tokio::main]

async fn main() {
    dotenvy::dotenv().ok();
    let token = env::var("DISCORD_TOKEN").expect("env variable `DISCORD_TOKEN");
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

    async fn message(&self, _ctx: Context, msg: Message) {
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
        // Button Styling
        let complete_button = CreateButton::new("task_complete")
            .label("✓ Complete")
            .style(ButtonStyle::Success);

        let repost_button = CreateButton::new("task_repost")
            .label("↻ Repost")
            .style(ButtonStyle::Secondary);

        let delete_button = CreateButton::new("task_delete")
            .label("× Delete")
            .style(ButtonStyle::Danger);

        // Message Builder
        let message = CreateMessage::new()
            .embed(embed)
            .button(complete_button)
            .button(repost_button)
            .button(delete_button);

        println!("{}", msg.content);
        if let Err(error) = msg.channel_id.send_message(&_ctx.http, message).await {
            println!("Failed to send message: {}", error);
        } else {
            if let Err(error) = msg.delete(&_ctx.http).await {
                println!("Failed to delete original message: {}", error);
            }
        }
    }

    async fn interaction_create(&self, _ctx: Context, interaction: Interaction) {
        if let Interaction::Component(mut component) = interaction {
            // Acknowdlge
            if let Err(error) = component
                .create_response(&_ctx.http, CreateInteractionResponse::Acknowledge)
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

                            let reopen_button = CreateButton::new("task_reopen")
                                .label("↶ Reopen")
                                .style(ButtonStyle::Secondary);
                            let delete_button = CreateButton::new("task_delete")
                                .label("× Delete")
                                .style(ButtonStyle::Danger);

                            let edited_message = EditMessage::new()
                                .embed(completed_embed)
                                .button(reopen_button)
                                .button(delete_button);

                            if let Err(error) =
                                component.message.edit(&_ctx.http, edited_message).await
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

                                let complete_button = CreateButton::new("task_complete")
                                    .label("✓ Complete")
                                    .style(ButtonStyle::Success);

                                let repost_button = CreateButton::new("task_repost")
                                    .label("↻ Repost")
                                    .style(ButtonStyle::Secondary);

                                let delete_button = CreateButton::new("task_delete")
                                    .label("× Delete")
                                    .style(ButtonStyle::Danger);

                                let edited_message = EditMessage::new()
                                    .embed(reopened_embed)
                                    .button(complete_button)
                                    .button(repost_button)
                                    .button(delete_button);

                                if let Err(error) =
                                    component.message.edit(&_ctx.http, edited_message).await
                                {
                                    println!("Failed to reopen task: {}", error);
                                    return;
                                }
                            }
                        }
                    }
                }
                "task_repost" => println!("Task Reposted"),
                "task_delete" => println!("Task Marked for Deletion"),
                _ => println!("Interaction Unknown"),
            }
        }
    }
}
