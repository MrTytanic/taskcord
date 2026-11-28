use serenity::Client;
use serenity::all::{
    Channel, ChannelId, ChannelType, Command, Context, CreateInteractionResponse, EventHandler,
    GatewayIntents, Interaction, Message, Ready, async_trait,
};
use std::env;

mod buttons;

mod tasks;
use tasks::{
    complete_task, create_task, delete_task, is_supported_message, reopen_task, repost_task,
};

mod commands;
use commands::{register_channel, register_command, unregister_channel, unregister_command};

pub const REGISTRATION_MARKER: &str = "[taskcord:enabled]";

struct Handler;

#[tokio::main(worker_threads = 2)]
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
    async fn ready(&self, ctx: Context, ready: Ready) {
        println!("{} Connected to Discord", ready.user.name);

        if let Err(error) =
            Command::set_global_commands(&ctx.http, vec![register_command(), unregister_command()])
                .await
        {
            println!("Failed to register global commands: {}", error);
        }
    }

    async fn message(&self, ctx: Context, msg: Message) {
        if !is_supported_message(&msg) {
            return;
        }

        if is_registered_channel(&ctx, msg.channel_id).await {
            create_task(&ctx, &msg).await;
        }
    }

    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        match interaction {
            Interaction::Component(mut component) => {
                if component.guild_id.is_none() {
                    return;
                }

                if !matches!(
                    component.data.custom_id.as_str(),
                    "task_complete" | "task_reopen" | "task_repost" | "task_delete"
                ) {
                    return;
                }

                if let Err(error) = component
                    .create_response(&ctx.http, CreateInteractionResponse::Acknowledge)
                    .await
                {
                    println!("Failed to acknowledge task interaction: {}", error);
                    return;
                }

                if !is_registered_channel(&ctx, component.channel_id).await {
                    return;
                }

                match component.data.custom_id.as_str() {
                    "task_complete" => complete_task(&ctx, &mut component.message).await,
                    "task_reopen" => reopen_task(&ctx, &mut component.message).await,
                    "task_repost" => repost_task(&ctx, &component.message).await,
                    "task_delete" => delete_task(&ctx, &component.message).await,
                    _ => {}
                }
            }
            Interaction::Command(command) => match command.data.name.as_str() {
                "register" => register_channel(&ctx, &command).await,
                "unregister" => unregister_channel(&ctx, &command).await,
                _ => println!("Unknown command: {}", command.data.name),
            },
            _ => {}
        }
    }
}

async fn is_registered_channel(ctx: &Context, channel_id: ChannelId) -> bool {
    match channel_id.to_channel(&ctx.http).await {
        Ok(Channel::Guild(channel)) => {
            channel.kind == ChannelType::Text
                && channel.topic.as_deref().is_some_and(|topic| {
                    topic.lines().any(|line| line.trim() == REGISTRATION_MARKER)
                })
        }

        Ok(_) => false,

        Err(error) => {
            println!("Failed to retrieve channel {}: {}", channel_id, error);
            false
        }
    }
}
