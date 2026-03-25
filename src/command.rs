use serenity::futures::lock::Mutex;
use std::sync::Arc;
use tyche::{Expr, dice::roller::FastRand};

use crate::message_utils;

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Context<'a> = poise::Context<'a, Data, Error>;
pub struct Data {
    pub(crate) dice_roller: Arc<Mutex<FastRand>>,
}

#[poise::command(slash_command)]
pub async fn roll(ctx: Context<'_>, expression: String) -> Result<(), Error> {
    let expr: Expr = expression.parse()?;
    let mut roller = ctx.data().dice_roller.lock().await;
    let evald = expr.eval(&mut *roller)?;
    let result = evald.calc()?;

    message_utils::roll_reply(ctx, expr.to_string(), evald.to_string(), result).await?;
    Ok(())
}
