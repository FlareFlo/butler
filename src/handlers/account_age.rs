use crate::ButlerResult;
use crate::db::action_journal::ModerationAction;
use crate::handlers::Handler;
use color_eyre::eyre::Context as _;
use serenity::all::{Context, CreateEmbed, CreateMessage, Message};
use std::ops::Add;
use tracing::{info, warn};

impl Handler {
    #[tracing::instrument(skip(self, ctx, msg), err)]
    pub async fn check_account_age_from_message(
        &self,
        ctx: &Context,
        msg: &Message,
    ) -> ButlerResult<()> {
        let Some(guild_id) = msg.guild_id else {
            return Ok(());
        };

        // Skip webhooks and bots
        if msg.webhook_id.is_some() || msg.author.bot {
            return Ok(());
        }

        self.check_account_age(ctx, &msg.author, guild_id).await
    }

    #[tracing::instrument(skip(self, ctx, user), err)]
    pub async fn check_account_age(
        &self,
        ctx: &Context,
        user: &serenity::all::User,
        guild_id: serenity::all::GuildId,
    ) -> ButlerResult<()> {
        let Some(min_age) = self
            .database
            .get_minimum_account_age(guild_id)
            .await
            .with_context(|| {
                format!("Failed to fetch minimum account age for guild {}", guild_id)
            })?
        else {
            // Minimum hours are not configured/enabled
            return Ok(());
        };

        let created_at = user.created_at();

        // Skip if user is old enough
        let now = chrono::Utc::now();
        if (now - *created_at).as_seconds_f64() > min_age.as_secs_f64() {
            return Ok(());
        }
        info!(
            "{} just messaged, their account was created at: {}",
            user.name, created_at
        );

        // DM user for kick reason, happens before kick because it cannot talk to users
        let good_on = created_at.add(min_age).timestamp();
        let user_message = CreateMessage::new().content(format!(
            "Your account must be at least {} old.\nYou may rejoin on <t:{good_on}:f>\nDO NOT REPLY TO THIS MESSAGE, IT IS AUTOMATED AND WILL NOT BE READ OR RESPONDED TO!",
            humantime::format_duration(min_age)
        ));
        if let Err(e) = user.direct_message(&ctx.http, user_message).await {
            warn!("Failed to DM user {}: {}", user.name, e);
        }

        let reason = format!(
            "Kicked user {}\nAccount created on: {}",
            user.id, created_at,
        );

        if let Err(e) = guild_id.kick_with_reason(&ctx.http, user.id, &reason).await {
            tracing::error!(
                "Failed to kick {}! Check bot permissions and role hierarchy. Error: {}",
                user.name,
                e
            );
            return Err(e.into());
        }
        warn!("Successfully kicked {} for being too new!", user.name);

        self.database
            .log_action_to_journal(guild_id, user.id, ModerationAction::KickedAccountAge, None)
            .await?;

        // Log the kick
        let embed = CreateEmbed::new()
            .title("Account Age Kick")
            .color(0xF57C00)
            .field("User", user.id.to_string(), true)
            .field(
                "Account created",
                format!("<t:{}:f>", created_at.timestamp()),
                true,
            )
            .field(
                "Minimum age",
                humantime::format_duration(min_age).to_string(),
                true,
            );
        self.log_embed(&ctx, embed, guild_id).await?;
        Ok(())
    }
}
