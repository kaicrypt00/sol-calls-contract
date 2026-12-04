use anchor_lang::prelude::Pubkey;

/// Minimum bet amount: 0.1 USDC (6 decimals).
pub const MIN_BET: u64 = 100_000;

/// Protocol fee: 3.00% charged strictly on winning profit (never principal or refunds).
pub const PROTOCOL_FEE_BPS: u64 = 300;
pub const BPS_DENOMINATOR: u64 = 10_000;

/// Classic SPL USDC decimals.
pub const USDC_DECIMALS: u8 = 6;

/// Bet sides (stored as u8 so off-chain indexers and UI never remap values).
pub const SIDE_YES: u8 = 1;
pub const SIDE_NO: u8 = 2;

/// Achievement badge IDs and bet-count thresholds.
pub const BADGE_STARTER: u8 = 0;
pub const BADGE_CALLER: u8 = 1;
pub const BADGE_ORACLE: u8 = 2;
pub const BADGE_OG: u8 = 3;

pub const STARTER_THRESHOLD: u64 = 1;
pub const CALLER_THRESHOLD: u64 = 10;
pub const ORACLE_THRESHOLD: u64 = 100;
pub const OG_THRESHOLD: u64 = 500;

/// Fixed UTF-8 byte limits for on-chain PDA allocation.
pub const MAX_TITLE_LEN: usize = 120;
pub const MAX_DESCRIPTION_LEN: usize = 1000;
pub const MAX_BANNER_URL_LEN: usize = 200;
pub const MAX_NAME_LEN: usize = 32;
pub const MAX_BIO_LEN: usize = 160;
pub const MAX_PFP_HASH_LEN: usize = 64;
pub const MAX_X_USERNAME_LEN: usize = 32;

/// PDA seeds.
pub const CONFIG_SEED: &[u8] = b"config";
pub const VAULT_SEED: &[u8] = b"vault";
pub const PREDICTION_SEED: &[u8] = b"prediction";
pub const BET_SEED: &[u8] = b"bet";
pub const STATS_SEED: &[u8] = b"stats";
pub const PROFILE_SEED: &[u8] = b"profile";
pub const BADGE_SEED: &[u8] = b"badge";

/// Fixed protocol admin #1: 5Y3oURmW3GnW4sLGyeLjv2egxU6r4hG4Ah61YscmETaZ
pub const ADMIN_ONE: Pubkey = Pubkey::new_from_array([
    67, 98, 235, 144, 194, 135, 81, 93, 213, 98, 137, 189, 165, 130, 223, 32,
    73, 101, 143, 173, 89, 171, 250, 92, 111, 18, 189, 56, 190, 244, 188, 234,
]);

/// Fixed protocol admin #2: 5ejJ5qRgE3Di4yw6ARKNW7hhJ1qKtvvJdjD69x5eYEqm
pub const ADMIN_TWO: Pubkey = Pubkey::new_from_array([
    69, 25, 15, 107, 73, 116, 144, 149, 28, 93, 8, 172, 109, 22, 25, 245,
    100, 111, 209, 48, 38, 81, 121, 171, 87, 255, 28, 0, 165, 30, 187, 72,
]);

/// Default treasury wallet: 3zkSdoKJtADN3wiUD8CaeMEBAL3AooRVcXBf96FkV4Hf
pub const DEFAULT_TREASURY: Pubkey = Pubkey::new_from_array([
    44, 130, 153, 151, 93, 179, 24, 71, 194, 30, 188, 210, 18, 106, 160, 59,
    57, 159, 10, 62, 135, 161, 253, 237, 94, 160, 85, 218, 14, 118, 53, 66,
]);

/// Default lock-only resolver wallet: 4VApmXs1ndfTPbxFBNyemzinXt9n9X6JLBHdm7rgLnf1
pub const DEFAULT_RESOLVER: Pubkey = Pubkey::new_from_array([
    51, 202, 110, 85, 150, 254, 111, 245, 39, 102, 96, 162, 131, 82, 152, 60,
    54, 161, 8, 122, 97, 121, 184, 236, 123, 155, 97, 195, 164, 148, 17, 120,
]);

pub fn is_hardcoded_admin(key: &Pubkey) -> bool {
    *key == ADMIN_ONE || *key == ADMIN_TWO
}

pub fn badge_threshold(badge_id: u8) -> Option<u64> {
    match badge_id {
        BADGE_STARTER => Some(STARTER_THRESHOLD),
        BADGE_CALLER => Some(CALLER_THRESHOLD),
        BADGE_ORACLE => Some(ORACLE_THRESHOLD),
        BADGE_OG => Some(OG_THRESHOLD),
        _ => None,
    }
}
