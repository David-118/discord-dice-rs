use serenity::{Client, all::GatewayIntents, futures::lock::Mutex};
use std::{env, fmt::Display, sync::Arc};
use tyche::{Expr, dice::roller::FastRand};

struct Data {
    dice_roller: Arc<Mutex<FastRand>>,
} // User data, which is stored and accessible in all command invocations
type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;

#[poise::command(slash_command)]
pub async fn roll(ctx: Context<'_>, expression: String) -> Result<(), Error> {
    let expr: Expr = expression.parse()?;
    let mut roller = ctx.data().dice_roller.lock().await;
    let evald = expr.eval(&mut *roller)?;
    let mut expr_string = expr.to_string();
    if expr_string.len() > 100 {
        expr_string.truncate(100);
        expr_string.push_str("...");
    }

    let long_message = format!(
        "Expression: `{}`\nRolls: `{}`\nTotal: `{}`\n",
        expr_string,
        evald,
        evald.calc()?
    );
    if long_message.len() <= 2000 {
        ctx.say(long_message).await?;
    } else {
        let shorter_message = format!(
            "Expression: `{}`\nRolls: `Unavaliable due to message length :(` \nTotal: `{}`\n",
            expr_string,
            evald.calc()?
        );
        ctx.say(shorter_message).await?;
    }
    Ok(())
}
impl Display for Data {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[DataType]")
    }
}

#[tokio::main]
async fn main() {
    let token = env::var("DISCORD_TOKEN")
        .expect("Expecte a token in the environment varable 'DISCORD_TOKEN'");

    let intents = GatewayIntents::non_privileged();
    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec![roll()],
            ..Default::default()
        })
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                Ok(Data {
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
