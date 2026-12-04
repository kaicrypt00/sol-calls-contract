use anchor_lang::prelude::*;

#[event]
pub struct TreasuryUpdated {
    pub previous_treasury: Pubkey,
    pub new_treasury: Pubkey,
}

#[event]
pub struct ResolverUpdated {
    pub previous_resolver: Pubkey,
    pub new_resolver: Pubkey,
}

#[event]
pub struct PredictionCreated {
    pub id: u64,
    pub title: String,
    pub deadline: i64,
    pub created_at: i64,
}

#[event]
pub struct PredictionRefunded {
    pub id: u64,
}

#[event]
pub struct DeadlineExtended {
    pub id: u64,
    pub new_deadline: i64,
}

#[event]
pub struct BettingLocked {
    pub id: u64,
    pub locked_at: i64,
}

#[event]
pub struct BettingUnlocked {
    pub id: u64,
    pub unlocked_at: i64,
}

#[event]
pub struct WinnerDeclared {
    pub prediction_id: u64,
    pub winning_side: u8,
    pub winning_pool: u64,
    pub losing_pool: u64,
}

#[event]
pub struct BetPlaced {
    pub prediction_id: u64,
    pub bettor: Pubkey,
    pub side: u8,
    pub amount: u64,
}

#[event]
pub struct WinningsClaimed {
    pub prediction_id: u64,
    pub bettor: Pubkey,
    pub payout: u64,
    pub fee: u64,
}

#[event]
pub struct RefundClaimed {
    pub prediction_id: u64,
    pub bettor: Pubkey,
    pub amount: u64,
}

#[event]
pub struct ProfileMinted {
    pub wallet: Pubkey,
    pub name: String,
    pub minted_at: i64,
}

#[event]
pub struct ProfileUpdated {
    pub wallet: Pubkey,
    pub name: String,
}

#[event]
pub struct BadgeMinted {
    pub wallet: Pubkey,
    pub badge_id: u8,
    pub bet_count: u64,
    pub minted_at: i64,
}
