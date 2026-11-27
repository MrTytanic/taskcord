use serenity::Client;
use serenity::all::Context;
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

        println!("{}", msg.content);
        if let Err(error) = msg.channel_id.say(&ctx.http, &msg.content).await {
            println!("Failed to send message: {}", error);
        }
    }
}