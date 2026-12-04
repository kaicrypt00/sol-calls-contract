use anchor_lang::prelude::*;

#[error_code]
pub enum SolCallsError {
    #[msg("Unauthorized: signer is not an admin")]
    Unauthorized,
    #[msg("Unauthorized: signer is not an admin or resolver")]
    NotAdminOrResolver,
    #[msg("Invalid USDC mint decimals; expected 6")]
    InvalidUsdcDecimals,
    #[msg("Invalid treasury address")]
    InvalidTreasury,
    #[msg("Invalid resolver address")]
    InvalidResolver,
    #[msg("Resolver address cannot be an admin")]
    ResolverCannotBeAdmin,
    #[msg("Title is required")]
    TitleRequired,
    #[msg("Title exceeds 120 bytes")]
    TitleTooLong,
    #[msg("Description is required")]
    DescriptionRequired,
    #[msg("Description exceeds 1000 bytes")]
    DescriptionTooLong,
    #[msg("Banner URL exceeds 200 bytes")]
    BannerUrlTooLong,
    #[msg("Deadline must be in the future")]
    DeadlineMustBeInFuture,
    #[msg("New deadline must be later than current deadline")]
    DeadlineMustBeLater,
    #[msg("Prediction is already settled")]
    AlreadySettled,
    #[msg("Can only lock an open prediction")]
    CanOnlyLockOpen,
    #[msg("Can only unlock a locked prediction")]
    CanOnlyUnlockLocked,
    #[msg("Lock betting or wait until deadline before declaring a winner")]
    LockBettingFirst,
    #[msg("Invalid side; must be YES (1) or NO (2)")]
    InvalidSide,
    #[msg("Bet amount must be at least 0.1 USDC")]
    BelowMinBet,
    #[msg("Prediction is not open for betting")]
    PredictionNotOpen,
    #[msg("Prediction deadline has passed")]
    DeadlinePassed,
    #[msg("Prediction is not settled yet")]
    NotSettledYet,
    #[msg("Prediction is not refunded")]
    NotRefunded,
    #[msg("Winnings or refund already claimed")]
    AlreadyClaimed,
    #[msg("You are on the losing side")]
    NotWinningSide,
    #[msg("Nothing to claim")]
    NothingToClaim,
    #[msg("Duplicate mutable token account provided")]
    DuplicateTokenAccount,
    #[msg("Profile name is required")]
    NameRequired,
    #[msg("Profile name exceeds 32 bytes")]
    NameTooLong,
    #[msg("Bio exceeds 160 bytes")]
    BioTooLong,
    #[msg("Profile picture hash exceeds 64 bytes")]
    PfpHashTooLong,
    #[msg("X username exceeds 32 bytes")]
    XUsernameTooLong,
    #[msg("Invalid badge ID; must be 0..=3")]
    InvalidBadge,
    #[msg("Not enough bets placed to mint this badge")]
    NotEnoughBets,
    #[msg("Arithmetic overflow")]
    MathOverflow,
}
