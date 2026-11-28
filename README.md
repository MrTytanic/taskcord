<div align="center">
  <img src="assets/taskcord-logo.png" alt="Taskcord Logo" width="96">

  <h1>Taskcord</h1>

  <p>
    A lightweight, open-source Discord task management bot written in Rust.
  </p>

  <p>
    <img src="https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white" alt="Rust">
    <img src="https://github.com/MrTytanic/taskcord/actions/workflows/docker.yml/badge.svg" alt="Docker Build">
    <img src="https://img.shields.io/badge/License-MIT-blue" alt="MIT License">
  </p>

  <p>
    <a href="https://discord.com/oauth2/authorize?client_id=1575587659412283545">Invite Taskcord</a>
    ·
    <a href="#self-hosting">Self-Hosting</a>
    ·
    <a href="https://github.com/MrTytanic/taskcord/issues">Report an Issue</a>
  </p>
</div>

## Overview

Taskcord is a lightweight, open-source Discord bot designed to simplify task management within Discord servers. It allows users to turn ordinary text channels into task lists, automatically converting messages into interactive tasks that can be completed, reopened, reposted, or deleted.

Written in Rust using [Serenity](https://github.com/serenity-rs/serenity) and [Tokio](https://tokio.rs/), Taskcord was developed with an emphasis on simplicity, performance, and minimal resource consumption.

Unlike traditional task management systems, Taskcord operates without a database, persistent application storage, or application-managed caching. Instead, task information and channel configuration are stored directly within Discord, allowing the bot to operate without maintaining its own persistent state.

## Getting Started

[Invite Taskcord](https://discord.com/oauth2/authorize?client_id=1575587659412283545) to your Discord server, create or select a text channel, and run `/register` to enable task management. Messages sent in the registered channel will automatically be converted into interactive tasks.

Tasks can be completed, reopened, reposted to the bottom of the channel, or deleted using their associated buttons. To disable task creation in a channel without removing existing tasks, use `/unregister`.

Both commands require the **Manage Channels** permission. Taskcord also requires permission to view channels, send messages, embed links, read message history, and manage messages. Administrator permissions are not required.

## Self-Hosting

Taskcord can be self-hosted using Docker Compose or compiled directly from source. A Discord application and bot token are required, with the Message Content Intent enabled in the [Discord Developer Portal](https://discord.com/developers/applications).

Clone the repository and create an `.env` file containing your bot token:

```dotenv
DISCORD_TOKEN=your_discord_bot_token_here
```

To run Taskcord using Docker Compose:

```bash
docker compose up -d
```

Alternatively, build and run Taskcord using Rust and Cargo:

```bash
cargo build --release --locked
cargo run --release --locked
```

The provided Docker Compose configuration runs Taskcord as a non-root user with a read-only filesystem, restricted capabilities, automatic restarts, and bounded log retention.

Precompiled Docker images are available for AMD64 and ARM64 through the [GitHub Container Registry](https://github.com/MrTytanic/taskcord/pkgs/container/taskcord).

## Limitations

Taskcord is intentionally designed around a minimal, stateless architecture. It supports standard text channels and text-based tasks but does not currently support attachments, polls, stickers, or replies as tasks.

Since task operations are handled through the Discord API without application-managed synchronization, simultaneous interactions may occasionally produce conflicting results or duplicate tasks. Channel registration also depends on the `[taskcord:enabled]` marker remaining on its own line in the channel topic.

## Acknowledgments

Taskcord was originally inspired by [Todo](https://github.com/GoodrichDev/Todo), a Discord task management bot developed by [GoodrichDev](https://github.com/GoodrichDev), whose original concept provided the foundation for this project.

## Privacy

Taskcord does not maintain a database or persist task content outside Discord. Additional information about message processing, operational logging, and data handling is available in the [Privacy Policy](PRIVACY.md).

## License

Taskcord is free and open-source software distributed under the [MIT License](LICENSE). Contributions and issue reports are welcome through the project's [GitHub repository](https://github.com/MrTytanic/taskcord).
