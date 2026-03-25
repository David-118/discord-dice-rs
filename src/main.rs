use poise::CreateReply;
use serenity::{
    Client,
    all::{CreateAttachment, GatewayIntents, MessageBuilder},
    futures::lock::Mutex,
};
use std::{env, fmt::Display, sync::Arc};
use tyche::{Expr, dice::roller::FastRand};

struct Data {
    dice_roller: Arc<Mutex<FastRand>>,
} // User data, which is stored and accessible in all command invocations
type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;

fn truncate_string(str: &mut String, size: usize) -> bool {
    if str.len() > size {
        str.truncate(size - 3);
        str.push_str("...");
        return true;
    }
    return false;
}

#[poise::command(slash_command)]
pub async fn roll(ctx: Context<'_>, expression: String) -> Result<(), Error> {
    let expr: Expr = expression.parse()?;
    let mut roller = ctx.data().dice_roller.lock().await;
    let evald = expr.eval(&mut *roller)?;

    let mut expr_string = expr.to_string();

    let mut roll_string = evald.to_string();

    let is_truncated =
        truncate_string(&mut expr_string, 100) | truncate_string(&mut roll_string, 1000);

    let result = evald.calc()?;

    let content = MessageBuilder::default()
        .push("Expression: ")
        .push_mono_safe(expr_string)
        .push("\nRolls: ")
        .push_mono_safe(roll_string)
        .push("\nResult: ")
        .push_mono_safe(result.to_string())
        .build();
    println!("{}", content);
    ctx.say(content).await?;

    if is_truncated {
        let raw_str = format!(
            "Expression:\n{}\n\nRolls:\n{}\nResult:\n{}",
            expr, evald, result
        );
        let bytes = raw_str.as_bytes();
        println!("{}", bytes.len());
        ctx.send(
            CreateReply::default()
                .content("Your reply was too long please refer to the text file for full details")
                .attachment(CreateAttachment::bytes(bytes, "summary.txt")),
        )
        .await?;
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
