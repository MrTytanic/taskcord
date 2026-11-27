use serenity::Client;
use serenity::all::ButtonStyle;
use serenity::all::Context;
use serenity::all::CreateButton;
use serenity::all::CreateEmbed;
use serenity::all::CreateEmbedAuthor;
use serenity::all::CreateMessage;
use serenity::all::EventHandler;
use serenity::all::GatewayIntents;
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
    async fn ready(&self, ctx: Context, ready: Ready) {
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
        if let Err(error) = msg.channel_id.send_message(&ctx.http, message).await {
            println!("Failed to send message: {}", error);
        } else {
            if let Err(error) = msg.delete(&ctx.http).await {
                println!("Failed to delete original message: {}", error);
            }
        }
    }
}