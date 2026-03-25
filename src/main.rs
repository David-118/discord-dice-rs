use serenity::{Client, all::GatewayIntents, futures::lock::Mutex};
use std::{env, sync::Arc};
use tyche::dice::roller::FastRand;

mod command;
mod message_utils;

#[tokio::main]
async fn main() {
    let token = env::var("DISCORD_TOKEN")
        .expect("Expecte a token in the environment varable 'DISCORD_TOKEN'");

    let intents = GatewayIntents::non_privileged();
    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec![command::roll()],
            ..Default::default()
        })
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                Ok(command::Data {
                    dice_roller: Arc::new(Mutex::new(FastRand::default())),
                })
            })
        })
        .build();

    let mut client = Client::builder(&token, intents)
        .framework(framework)
        .await
        .expect("Client could not be constructed");

    if let Err(why) = client.start().await {
        println!("Client Error: {why:?}");
    }
}
