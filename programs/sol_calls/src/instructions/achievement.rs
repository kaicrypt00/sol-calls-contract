use anchor_lang::prelude::*;

use crate::constants::{badge_threshold, BADGE_SEED, STATS_SEED};
use crate::errors::SolCallsError;
use crate::events::BadgeMinted;
use crate::state::{Badge, UserStats};

#[derive(Accounts)]
#[instruction(badge_id: u8)]
pub struct MintBadge<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [STATS_SEED, user.key().as_ref()],
        bump = stats.bump,
        has_one = user
    )]
    pub stats: Box<Account<'info, UserStats>>,

    #[account(
        init,
        payer = user,
        space = 8 + Badge::INIT_SPACE,
        seeds = [BADGE_SEED, user.key().as_ref(), &[badge_id]],
        bump
    )]
    pub badge: Box<Account<'info, Badge>>,

    pub system_program: Program<'info, System>,
}

pub fn handle_mint_badge(ctx: Context<MintBadge>, badge_id: u8) -> Result<()> {
    let threshold = badge_threshold(badge_id).ok_or(SolCallsError::InvalidBadge)?;

    let stats = &mut ctx.accounts.stats;
    require!(stats.bet_count >= threshold, SolCallsError::NotEnoughBets);

    let now = Clock::get()?.unix_timestamp;
    let user_key = ctx.accounts.user.key();

    stats.badge_count = stats
        .badge_count
        .checked_add(1)
        .ok_or(SolCallsError::MathOverflow)?;

    let badge = &mut ctx.accounts.badge;
    badge.user = user_key;
    badge.badge_id = badge_id;
    badge.minted_at = now;
    badge.minted_at_bet = stats.bet_count;
    badge.bump = ctx.bumps.badge;

    emit!(BadgeMinted {
        wallet: user_key,
        badge_id,
        bet_count: stats.bet_count,
        minted_at: now,
    });

    Ok(())
}
