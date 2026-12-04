use anchor_lang::prelude::*;

use crate::constants::{
    MAX_BANNER_URL_LEN, MAX_BIO_LEN, MAX_DESCRIPTION_LEN, MAX_NAME_LEN, MAX_PFP_HASH_LEN,
    MAX_TITLE_LEN, MAX_X_USERNAME_LEN,
};

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace)]
pub enum PredictionStatus {
    Open,     // 0
    Locked,   // 1
    YesWins,  // 2
    NoWins,   // 3
    Refunded, // 4
}

/// Global protocol configuration PDA: ["config"].
#[account]
#[derive(InitSpace)]
pub struct Config {
    pub admin_one: Pubkey,
    pub admin_two: Pubkey,
    pub treasury: Pubkey,
    pub resolver: Pubkey,
    pub usdc_mint: Pubkey,
    pub next_id: u64,
    pub bump: u8,
    pub vault_bump: u8,
}

impl Config {
    pub fn is_admin(&self, key: &Pubkey) -> bool {
        *key == self.admin_one || *key == self.admin_two
    }

    pub fn is_admin_or_resolver(&self, key: &Pubkey) -> bool {
        self.is_admin(key) || *key == self.resolver
    }
}

/// Prediction market PDA: ["prediction", id.to_le_bytes()].
#[account]
#[derive(InitSpace)]
pub struct Prediction {
    pub id: u64,
    pub deadline: i64,
    pub status: PredictionStatus,
    pub yes_pool: u64,
    pub no_pool: u64,
    pub total_bettors: u64,
    pub created_at: i64,
    pub bump: u8,
    #[max_len(MAX_TITLE_LEN)]
    pub title: String,
    #[max_len(MAX_DESCRIPTION_LEN)]
    pub description: String,
    #[max_len(MAX_BANNER_URL_LEN)]
    pub banner_url: String,
}

/// Per-user bet PDA on a market: ["bet", prediction.key(), bettor.key()].
#[account]
#[derive(InitSpace)]
pub struct Bet {
    pub prediction: Pubkey,
    pub bettor: Pubkey,
    pub side: u8,
    pub amount: u64,
    pub claimed: bool,
    pub bump: u8,
}

/// Per-user lifetime counter PDA: ["stats", user.key()].
#[account]
#[derive(InitSpace)]
pub struct UserStats {
    pub user: Pubkey,
    pub bet_count: u64,
    pub badge_count: u64,
    pub bump: u8,
}

/// On-chain profile PDA: ["profile", authority.key()].
#[account]
#[derive(InitSpace)]
pub struct Profile {
    pub authority: Pubkey,
    pub minted_at: i64,
    pub bump: u8,
    #[max_len(MAX_NAME_LEN)]
    pub name: String,
    #[max_len(MAX_BIO_LEN)]
    pub bio: String,
    #[max_len(MAX_PFP_HASH_LEN)]
    pub pfp_hash: String,
    #[max_len(MAX_X_USERNAME_LEN)]
    pub x_username: String,
}

/// Non-transferable achievement badge PDA: ["badge", user.key(), &[badge_id]].
#[account]
#[derive(InitSpace)]
pub struct Badge {
    pub user: Pubkey,
    pub badge_id: u8,
    pub minted_at: i64,
    pub minted_at_bet: u64,
    pub bump: u8,
}
