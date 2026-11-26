use std::env;
use serenity::Client;
use serenity::all::GatewayIntents;

#[tokio::main]

async fn main() {
    let token = env::var("DISCORD_TOKEN")
        .expect("env variable `DISCORD_TOKEN");
    let intents = GatewayIntents::GUILDS;
    let mut client = Client::builder(token, intents)
        .await
        .expect("Failed to initialize Discord client.");
    client.start().await
        .expect("Failed to connect.");
}