use crate::command;
use poise::{CreateReply, serenity_prelude::CreateAttachment};
use serenity::all::MessageBuilder;

fn truncate_string(str: &mut String, size: usize) -> bool {
    if str.len() > size {
        str.truncate(size - 3);
        str.push_str("...");
        return true;
    }
    return false;
}

pub async fn roll_reply(
    ctx: command::Context<'_>,
    expr: String,
    rolls: String,
    result: i32,
) -> Result<(), command::Error> {
    let mut expr_truncate = expr.clone();
    let mut rolls_truncate = rolls.clone();
    let is_truncated =
        truncate_string(&mut expr_truncate, 100) | truncate_string(&mut rolls_truncate, 1000);

    let content = MessageBuilder::default()
        .push("Expression: ")
        .push_mono_safe(expr_truncate)
        .push("\nRolls: ")
        .push_mono_safe(rolls_truncate)
        .push("\nResult: ")
        .push_mono_safe(result.to_string())
        .build();
    ctx.say(content).await?;

    if is_truncated {
        detailed_reply(ctx, expr, rolls, result).await?;
    }

    Ok(())
}

pub async fn detailed_reply(
    ctx: command::Context<'_>,
    expr: String,
    rolls: String,
    result: i32,
) -> Result<(), command::Error> {
    let raw_str = format!(
        "Expression:\n{}\n\nRolls:\n{}\n\nResult:\n{}",
        expr, rolls, result
    );
    let bytes = raw_str.as_bytes();

    ctx.send(
        CreateReply::default()
            .content("Your reply was too long please refer to the text file for full details")
            .attachment(CreateAttachment::bytes(bytes, "summary.txt")),
    )
    .await?;
    Ok(())
}
