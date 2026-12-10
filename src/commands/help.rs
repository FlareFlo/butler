use crate::ButlerResult;
use crate::commands::PoiseContext;
use poise::CreateReply;
use std::fmt::Write as _;

#[poise::command(
    slash_command,
    description_localized("en-US", "Show available commands")
)]
pub async fn help(ctx: PoiseContext<'_>) -> ButlerResult<()> {
    let rows: Vec<(String, &str)> = ctx
        .framework()
        .options()
        .commands
        .iter()
        .filter(|cmd| !cmd.hide_in_help && cmd.slash_action.is_some())
        .map(|cmd| {
            let desc = cmd
                .description
                .as_deref()
                .or_else(|| {
                    cmd.description_localizations
                        .iter()
                        .find(|(locale, _)| locale.as_ref() == "en-US")
                        .map(|(_, desc)| desc.as_ref())
                })
                .unwrap_or("");
            (format!("  /{}", cmd.name), desc)
        })
        .collect();

    let max_name = rows.iter().map(|(name, _)| name.len()).max().unwrap_or(0);
    let mut out = String::from("```\nCommands:\n");
    for (name, desc) in rows {
        let padding = " ".repeat(max_name - name.len() + 3);
        let _ = writeln!(out, "{name}{padding}{desc}");
    }
    out.push_str("```");

    ctx.send(CreateReply::default().content(out).ephemeral(true))
        .await?;
    Ok(())
}
