use serenity::{
    async_trait,
    model::{
        application::{Command, ComponentInteraction, Interaction},
        gateway::Ready,
    },
    prelude::*,
};
use std::env;

mod components;
use components::{home_components, category_components, respond_v2};

struct Moon;

#[async_trait]
impl EventHandler for Moon {
    async fn ready(&self, ctx: Context, ready: Ready) {
        println!("MOON online as {}", ready.user.name);
        if let Err(e) = Command::create_global_command(
            &ctx.http,
            serenity::builder::CreateCommand::new("help")
                .description("Open the MOON premium help menu")
        ).await {
            eprintln!("Command registration: {e}");
        }
    }

    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        match interaction {
            Interaction::Command(cmd) if cmd.data.name == "help" => {
                if let Err(e) = cmd.create_response(
                    &ctx.http,
                    serenity::builder::CreateInteractionResponse::Message(
                        serenity::builder::CreateInteractionResponseMessage::new()
                            .content("🌙 MOON help menu starter. Components V2 payload integration is in progress.")
                    )
                ).await {
                    eprintln!("Help response: {e}");
                }
            }
            Interaction::Component(component) => {
                handle_component(ctx, component).await;
            }
            _ => {}
        }
    }
}

async fn handle_component(ctx: Context, component: ComponentInteraction) {
    let selected = match &component.data.kind {
        serenity::model::application::ComponentInteractionDataKind::StringSelect { values } =>
            values.first().map(String::as_str),
        _ => None,
    };
    let id = component.data.custom_id.as_str();
    let _layout = if id == "moon:home" { home_components() }
        else if id == "moon:category" { category_components(selected.unwrap_or("music")) }
        else { home_components() };

    // Acknowledge the interaction to avoid the timeout. Layout rendering is a placeholder.
    if let Err(e) = component.create_response(
        &ctx.http,
        serenity::builder::CreateInteractionResponse::Message(
            serenity::builder::CreateInteractionResponseMessage::new()
                .content("🌙 MOON navigation received.")
        )
    ).await {
        eprintln!("Component response: {e}");
    }
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let token = env::var("DISCORD_TOKEN").expect("DISCORD_TOKEN missing");
    let mut client = Client::builder(&token, GatewayIntents::GUILDS)
        .event_handler(Moon)
        .await.expect("Client creation failed");
    if let Err(e) = client.start().await { eprintln!("Client error: {e}"); }
}
