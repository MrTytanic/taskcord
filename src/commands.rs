use serenity::all::{
    Channel, ChannelType, CommandInteraction, Context, CreateCommand, EditChannel,
    EditInteractionResponse, Permissions,
};
use std::future::Future;
use std::time::Duration;

const PROGRESS_DELAY: Duration = Duration::from_secs(3);
const OPERATION_TIMEOUT: Duration = Duration::from_secs(30);
const RESPONSE_LIFETIME: Duration = Duration::from_secs(10);

pub fn register_command() -> CreateCommand {
    CreateCommand::new("register")
        .description("Register this channel for task management")
        .default_member_permissions(Permissions::MANAGE_CHANNELS)
}

pub fn unregister_command() -> CreateCommand {
    CreateCommand::new("unregister")
        .description("Unregister this channel from task management")
        .default_member_permissions(Permissions::MANAGE_CHANNELS)
}

pub async fn register_channel(ctx: &Context, command: &CommandInteraction) {
    execute_command(ctx, command, register_channel_inner(ctx, command)).await;
}

async fn register_channel_inner(ctx: &Context, command: &CommandInteraction) -> String {
    if command.guild_id.is_none() {
        return "This command can only be used in a server.".to_string();
    }

    if !command
        .member
        .as_ref()
        .and_then(|member| member.permissions)
        .is_some_and(|permissions| permissions.contains(Permissions::MANAGE_CHANNELS))
    {
        return "You do not have permission to manage channels.".to_string();
    }

    let mut channel = match command.channel_id.to_channel(&ctx.http).await {
        Ok(Channel::Guild(channel)) => channel,
        Err(error) => {
            println!(
                "Failed to retrieve channel {}: {}",
                command.channel_id, error
            );
            return "Unable to retrieve this channel.".to_string();
        }
        _ => return "Unable to retrieve this channel.".to_string(),
    };

    if channel.kind != ChannelType::Text {
        return "Only text channels can be registered.".to_string();
    }

    let topic = channel.topic.as_deref().unwrap_or("");

    if topic
        .lines()
        .any(|line| line.trim() == "[taskcord:enabled]")
    {
        return "This channel is already registered.".to_string();
    }

    let new_topic = if topic.is_empty() {
        "[taskcord:enabled]".to_string()
    } else {
        format!("{}\n[taskcord:enabled]", topic)
    };

    if new_topic.encode_utf16().count() > 1024 {
        return "The channel topic is too long to register this channel.".to_string();
    }

    let builder = EditChannel::new().topic(new_topic);

    if let Err(error) = channel.edit(&ctx.http, builder).await {
        println!(
            "Failed to register channel {}: {}",
            command.channel_id, error
        );
        return "Unable to register this channel. Check my permissions.".to_string();
    }

    "This channel has been registered for task management.".to_string()
}

pub async fn unregister_channel(ctx: &Context, command: &CommandInteraction) {
    execute_command(ctx, command, unregister_channel_inner(ctx, command)).await;
}

async fn unregister_channel_inner(ctx: &Context, command: &CommandInteraction) -> String {
    if command.guild_id.is_none() {
        return "This command can only be used in a server.".to_string();
    }

    if !command
        .member
        .as_ref()
        .and_then(|member| member.permissions)
        .is_some_and(|permissions| permissions.contains(Permissions::MANAGE_CHANNELS))
    {
        return "You do not have permission to manage channels.".to_string();
    }

    let mut channel = match command.channel_id.to_channel(&ctx.http).await {
        Ok(Channel::Guild(channel)) => channel,
        Err(error) => {
            println!(
                "Failed to retrieve channel {}: {}",
                command.channel_id, error
            );
            return "Unable to retrieve this channel.".to_string();
        }
        _ => return "Unable to retrieve this channel.".to_string(),
    };

    if channel.kind != ChannelType::Text {
        return "Only text channels can be unregistered.".to_string();
    }

    let topic = channel.topic.as_deref().unwrap_or("");

    if !topic
        .lines()
        .any(|line| line.trim() == "[taskcord:enabled]")
    {
        return "This channel is not registered.".to_string();
    }

    let new_topic = topic
        .lines()
        .filter(|line| line.trim() != "[taskcord:enabled]")
        .collect::<Vec<_>>()
        .join("\n");

    let builder = EditChannel::new().topic(new_topic);

    if let Err(error) = channel.edit(&ctx.http, builder).await {
        println!(
            "Failed to unregister channel {}: {}",
            command.channel_id, error
        );
        return "Unable to unregister this channel. Check my permissions.".to_string();
    }

    "This channel has been unregistered from task management.".to_string()
}

async fn execute_command<F>(ctx: &Context, command: &CommandInteraction, operation: F)
where
    F: Future<Output = String> + Send,
{
    if let Err(error) = command.defer_ephemeral(&ctx.http).await {
        println!("Failed to defer {} command: {}", command.data.name, error);
        return;
    }

    let operation = tokio::time::timeout(OPERATION_TIMEOUT, operation);

    tokio::pin!(operation);

    let result = tokio::select! {
        result = &mut operation => result,

        _ = tokio::time::sleep(PROGRESS_DELAY) => {
            let builder = EditInteractionResponse::new()
                .content("Discord is taking longer than expected. Please wait...");

            let progress = command.edit_response(&ctx.http, builder);

            tokio::pin!(progress);

            tokio::select! {
                result = &mut operation => result,

                progress_result = &mut progress => {
                    if let Err(error) = progress_result {
                        println!("Failed to send progress notification: {}", error);
                    }

                    operation.await
                }
            }
        }
    };

    let response = match result {
        Ok(response) => response,
        Err(_) => {
            println!(
                "Command {} timed out in channel {}",
                command.data.name, command.channel_id
            );
            "The operation timed out. Please check the channel topic before trying again."
                .to_string()
        }
    };

    send_temporary_response(ctx, command, response).await;
}

async fn send_temporary_response(ctx: &Context, command: &CommandInteraction, response: String) {
    let builder = EditInteractionResponse::new().content(response);

    if let Err(error) = command.edit_response(&ctx.http, builder).await {
        println!("Failed to send command response: {}", error);
        return;
    }

    let http = ctx.http.clone();
    let command = command.clone();

    tokio::spawn(async move {
        tokio::time::sleep(RESPONSE_LIFETIME).await;

        if let Err(error) = command.delete_response(&http).await {
            println!("Failed to delete command response: {}", error);
        }
    });
}
