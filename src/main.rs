use serenity::Client;
use serenity::all::{
    Context, CreateInteractionResponse, EventHandler, GatewayIntents, Interaction, Message, Ready,
    async_trait,
};
use std::env;

mod buttons;

mod tasks;
use tasks::{complete_task, create_task, delete_task, reopen_task, repost_task};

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

        create_task(&ctx, &msg).await;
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
                "task_complete" => complete_task(&ctx, &mut component.message).await,
                "task_reopen" => reopen_task(&ctx, &mut component.message).await,
                "task_repost" => repost_task(&ctx, &component.message).await,
                "task_delete" => delete_task(&ctx, &component.message).await,
                _ => println!("Interaction Unknown"),
            }
        }
    }
}
