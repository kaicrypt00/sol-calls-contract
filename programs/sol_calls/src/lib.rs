use anchor_lang::prelude::*;
use solana_security_txt::security_txt;

pub mod constants;
pub mod errors;
pub mod events;
pub mod instructions;
pub mod state;

pub use instructions::*;
pub use state::*;

declare_id!("o287gUCYmFxrRtaroEqoj2iEg9ZLJHKqfbtU6WSuRWS");

#[cfg(not(feature = "no-entrypoint"))]
security_txt! {
    name: "Sol Calls",
    project_url: "https://sol-calls.vercel.app",
    contacts: "email:solcalls02@gmail.com,link:https://github.com/kaicrypt00/sol-calls-contract",
    policy: "https://github.com/kaicrypt00/sol-calls-contract/blob/main/SECURITY.md",
    preferred_languages: "en",
    source_code: "https://github.com/kaicrypt00/sol-calls-contract"
}

/// Sol Calls v1.0 — Decentralized Prediction Protocol on Solana.
///
/// Unified Anchor program covering pari-mutuel USDC prediction markets,
/// on-chain trader profiles, and bet-milestone achievement badges.
#[program]
pub mod sol_calls {
    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>,
        treasury: Pubkey,
        resolver: Pubkey,
    ) -> Result<()> {
        instructions::admin::handle_initialize(ctx, treasury, resolver)
    }

    pub fn create_prediction(
        ctx: Context<CreatePrediction>,
        title: String,
        description: String,
        banner_url: String,
        deadline: i64,
    ) -> Result<()> {
        instructions::admin::handle_create_prediction(ctx, title, description, banner_url, deadline)
    }

    pub fn refund_prediction(ctx: Context<AdminPredictionAction>) -> Result<()> {
        instructions::admin::handle_refund_prediction(ctx)
    }

    pub fn extend_deadline(
        ctx: Context<AdminPredictionAction>,
        new_deadline: i64,
    ) -> Result<()> {
        instructions::admin::handle_extend_deadline(ctx, new_deadline)
    }

    pub fn lock_betting(ctx: Context<LockBetting>) -> Result<()> {
        instructions::admin::handle_lock_betting(ctx)
    }

    pub fn unlock_betting(ctx: Context<AdminPredictionAction>) -> Result<()> {
        instructions::admin::handle_unlock_betting(ctx)
    }

    pub fn declare_winner(
        ctx: Context<AdminPredictionAction>,
        winning_side: u8,
    ) -> Result<()> {
        instructions::admin::handle_declare_winner(ctx, winning_side)
    }

    pub fn set_treasury(ctx: Context<UpdateConfig>, new_treasury: Pubkey) -> Result<()> {
        instructions::admin::handle_set_treasury(ctx, new_treasury)
    }

    pub fn set_resolver(ctx: Context<UpdateConfig>, new_resolver: Pubkey) -> Result<()> {
        instructions::admin::handle_set_resolver(ctx, new_resolver)
    }

    pub fn place_bet(ctx: Context<PlaceBet>, side: u8, amount: u64) -> Result<()> {
        instructions::betting::handle_place_bet(ctx, side, amount)
    }

    pub fn claim_winnings(ctx: Context<ClaimWinnings>) -> Result<()> {
        instructions::betting::handle_claim_winnings(ctx)
    }

    pub fn claim_refund(ctx: Context<ClaimRefund>) -> Result<()> {
        instructions::betting::handle_claim_refund(ctx)
    }

    pub fn mint_profile(
        ctx: Context<MintProfile>,
        name: String,
        bio: String,
        pfp_hash: String,
        x_username: String,
    ) -> Result<()> {
        instructions::profile::handle_mint_profile(ctx, name, bio, pfp_hash, x_username)
    }

    pub fn update_profile(
        ctx: Context<UpdateProfile>,
        name: String,
        bio: String,
        pfp_hash: String,
        x_username: String,
    ) -> Result<()> {
        instructions::profile::handle_update_profile(ctx, name, bio, pfp_hash, x_username)
    }

    pub fn mint_badge(ctx: Context<MintBadge>, badge_id: u8) -> Result<()> {
        instructions::achievement::handle_mint_badge(ctx, badge_id)
    }
}
