use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{Mint, Token, TokenAccount};

use crate::constants::{
    is_hardcoded_admin, ADMIN_ONE, ADMIN_TWO, CONFIG_SEED, MAX_BANNER_URL_LEN,
    MAX_DESCRIPTION_LEN, MAX_TITLE_LEN, PREDICTION_SEED, SIDE_NO, SIDE_YES, USDC_DECIMALS,
    VAULT_SEED,
};
use crate::errors::SolCallsError;
use crate::events::{
    BettingLocked, BettingUnlocked, DeadlineExtended, PredictionCreated, PredictionRefunded,
    ResolverUpdated, TreasuryUpdated, WinnerDeclared,
};
use crate::state::{Config, Prediction, PredictionStatus};

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init,
        payer = admin,
        space = 8 + Config::INIT_SPACE,
        seeds = [CONFIG_SEED],
        bump
    )]
    pub config: Box<Account<'info, Config>>,

    pub usdc_mint: Box<Account<'info, Mint>>,

    /// CHECK: PDA with no data; acts solely as the authority for the program's USDC vault ATA.
    #[account(seeds = [VAULT_SEED], bump)]
    pub vault_authority: UncheckedAccount<'info>,

    #[account(
        init,
        payer = admin,
        associated_token::mint = usdc_mint,
        associated_token::authority = vault_authority
    )]
    pub vault_usdc: Box<Account<'info, TokenAccount>>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CreatePrediction<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [CONFIG_SEED],
        bump = config.bump
    )]
    pub config: Box<Account<'info, Config>>,

    #[account(
        init,
        payer = admin,
        space = 8 + Prediction::INIT_SPACE,
        seeds = [PREDICTION_SEED, config.next_id.to_le_bytes().as_ref()],
        bump
    )]
    pub prediction: Box<Account<'info, Prediction>>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AdminPredictionAction<'info> {
    pub admin: Signer<'info>,

    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Box<Account<'info, Config>>,

    #[account(
        mut,
        seeds = [PREDICTION_SEED, prediction.id.to_le_bytes().as_ref()],
        bump = prediction.bump
    )]
    pub prediction: Box<Account<'info, Prediction>>,
}

#[derive(Accounts)]
pub struct LockBetting<'info> {
    pub authority: Signer<'info>,

    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Box<Account<'info, Config>>,

    #[account(
        mut,
        seeds = [PREDICTION_SEED, prediction.id.to_le_bytes().as_ref()],
        bump = prediction.bump
    )]
    pub prediction: Box<Account<'info, Prediction>>,
}

#[derive(Accounts)]
pub struct UpdateConfig<'info> {
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [CONFIG_SEED],
        bump = config.bump
    )]
    pub config: Box<Account<'info, Config>>,

    /// CHECK: PDA with no data; checked to ensure treasury/resolver are never set to the vault authority.
    #[account(seeds = [VAULT_SEED], bump = config.vault_bump)]
    pub vault_authority: UncheckedAccount<'info>,
}

pub fn handle_initialize(
    ctx: Context<Initialize>,
    treasury: Pubkey,
    resolver: Pubkey,
) -> Result<()> {
    // Only one of the two fixed admins may initialize so nobody can frontrun setup.
    require!(
        is_hardcoded_admin(&ctx.accounts.admin.key()),
        SolCallsError::Unauthorized
    );
    require!(
        ctx.accounts.usdc_mint.decimals == USDC_DECIMALS,
        SolCallsError::InvalidUsdcDecimals
    );

    let vault_key = ctx.accounts.vault_authority.key();
    require!(
        treasury != Pubkey::default() && treasury != vault_key && treasury != crate::ID,
        SolCallsError::InvalidTreasury
    );
    require!(
        resolver != Pubkey::default() && resolver != vault_key && resolver != crate::ID,
        SolCallsError::InvalidResolver
    );
    require!(
        !is_hardcoded_admin(&resolver),
        SolCallsError::ResolverCannotBeAdmin
    );

    let config = &mut ctx.accounts.config;
    config.admin_one = ADMIN_ONE;
    config.admin_two = ADMIN_TWO;
    config.treasury = treasury;
    config.resolver = resolver;
    config.usdc_mint = ctx.accounts.usdc_mint.key();
    config.next_id = 1;
    config.bump = ctx.bumps.config;
    config.vault_bump = ctx.bumps.vault_authority;

    emit!(TreasuryUpdated {
        previous_treasury: Pubkey::default(),
        new_treasury: treasury,
    });
    emit!(ResolverUpdated {
        previous_resolver: Pubkey::default(),
        new_resolver: resolver,
    });

    Ok(())
}

pub fn handle_create_prediction(
    ctx: Context<CreatePrediction>,
    title: String,
    description: String,
    banner_url: String,
    deadline: i64,
) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require!(
        config.is_admin(&ctx.accounts.admin.key()),
        SolCallsError::Unauthorized
    );

    require!(!title.is_empty(), SolCallsError::TitleRequired);
    require!(title.len() <= MAX_TITLE_LEN, SolCallsError::TitleTooLong);
    require!(!description.is_empty(), SolCallsError::DescriptionRequired);
    require!(
        description.len() <= MAX_DESCRIPTION_LEN,
        SolCallsError::DescriptionTooLong
    );
    require!(
        banner_url.len() <= MAX_BANNER_URL_LEN,
        SolCallsError::BannerUrlTooLong
    );

    let now = Clock::get()?.unix_timestamp;
    require!(deadline > now, SolCallsError::DeadlineMustBeInFuture);

    let id = config.next_id;
    config.next_id = id.checked_add(1).ok_or(SolCallsError::MathOverflow)?;

    let prediction = &mut ctx.accounts.prediction;
    prediction.id = id;
    prediction.deadline = deadline;
    prediction.status = PredictionStatus::Open;
    prediction.yes_pool = 0;
    prediction.no_pool = 0;
    prediction.total_bettors = 0;
    prediction.created_at = now;
    prediction.bump = ctx.bumps.prediction;
    prediction.title = title.clone();
    prediction.description = description;
    prediction.banner_url = banner_url;

    emit!(PredictionCreated {
        id,
        title,
        deadline,
        created_at: now,
    });

    Ok(())
}

pub fn handle_refund_prediction(ctx: Context<AdminPredictionAction>) -> Result<()> {
    require!(
        ctx.accounts.config.is_admin(&ctx.accounts.admin.key()),
        SolCallsError::Unauthorized
    );

    let prediction = &mut ctx.accounts.prediction;
    require!(
        prediction.status == PredictionStatus::Open || prediction.status == PredictionStatus::Locked,
        SolCallsError::AlreadySettled
    );

    prediction.status = PredictionStatus::Refunded;

    emit!(PredictionRefunded { id: prediction.id });

    Ok(())
}

pub fn handle_extend_deadline(
    ctx: Context<AdminPredictionAction>,
    new_deadline: i64,
) -> Result<()> {
    require!(
        ctx.accounts.config.is_admin(&ctx.accounts.admin.key()),
        SolCallsError::Unauthorized
    );

    let prediction = &mut ctx.accounts.prediction;
    require!(
        prediction.status == PredictionStatus::Open || prediction.status == PredictionStatus::Locked,
        SolCallsError::AlreadySettled
    );

    let now = Clock::get()?.unix_timestamp;
    require!(
        new_deadline > prediction.deadline,
        SolCallsError::DeadlineMustBeLater
    );
    require!(new_deadline > now, SolCallsError::DeadlineMustBeInFuture);

    prediction.deadline = new_deadline;

    emit!(DeadlineExtended {
        id: prediction.id,
        new_deadline,
    });

    Ok(())
}

pub fn handle_lock_betting(ctx: Context<LockBetting>) -> Result<()> {
    require!(
        ctx.accounts
            .config
            .is_admin_or_resolver(&ctx.accounts.authority.key()),
        SolCallsError::NotAdminOrResolver
    );

    let prediction = &mut ctx.accounts.prediction;
    require!(
        prediction.status == PredictionStatus::Open,
        SolCallsError::CanOnlyLockOpen
    );

    let now = Clock::get()?.unix_timestamp;
    prediction.status = PredictionStatus::Locked;

    emit!(BettingLocked {
        id: prediction.id,
        locked_at: now,
    });

    Ok(())
}

pub fn handle_unlock_betting(ctx: Context<AdminPredictionAction>) -> Result<()> {
    require!(
        ctx.accounts.config.is_admin(&ctx.accounts.admin.key()),
        SolCallsError::Unauthorized
    );

    let prediction = &mut ctx.accounts.prediction;
    require!(
        prediction.status == PredictionStatus::Locked,
        SolCallsError::CanOnlyUnlockLocked
    );

    let now = Clock::get()?.unix_timestamp;
    prediction.status = PredictionStatus::Open;

    emit!(BettingUnlocked {
        id: prediction.id,
        unlocked_at: now,
    });

    Ok(())
}

pub fn handle_declare_winner(
    ctx: Context<AdminPredictionAction>,
    winning_side: u8,
) -> Result<()> {
    require!(
        ctx.accounts.config.is_admin(&ctx.accounts.admin.key()),
        SolCallsError::Unauthorized
    );
    require!(
        winning_side == SIDE_YES || winning_side == SIDE_NO,
        SolCallsError::InvalidSide
    );

    let prediction = &mut ctx.accounts.prediction;
    require!(
        prediction.status == PredictionStatus::Open || prediction.status == PredictionStatus::Locked,
        SolCallsError::AlreadySettled
    );

    let now = Clock::get()?.unix_timestamp;
    require!(
        prediction.status == PredictionStatus::Locked
            || (prediction.status == PredictionStatus::Open && now >= prediction.deadline),
        SolCallsError::LockBettingFirst
    );

    // Empty opposing side triggers an automatic 100% refund with 0% fee.
    if prediction.yes_pool == 0 || prediction.no_pool == 0 {
        prediction.status = PredictionStatus::Refunded;
        emit!(PredictionRefunded { id: prediction.id });
        return Ok(());
    }

    let (winning_pool, losing_pool) = if winning_side == SIDE_YES {
        prediction.status = PredictionStatus::YesWins;
        (prediction.yes_pool, prediction.no_pool)
    } else {
        prediction.status = PredictionStatus::NoWins;
        (prediction.no_pool, prediction.yes_pool)
    };

    emit!(WinnerDeclared {
        prediction_id: prediction.id,
        winning_side,
        winning_pool,
        losing_pool,
    });

    Ok(())
}

pub fn handle_set_treasury(ctx: Context<UpdateConfig>, new_treasury: Pubkey) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require!(
        config.is_admin(&ctx.accounts.admin.key()),
        SolCallsError::Unauthorized
    );

    let vault_key = ctx.accounts.vault_authority.key();
    require!(
        new_treasury != Pubkey::default() && new_treasury != vault_key && new_treasury != crate::ID,
        SolCallsError::InvalidTreasury
    );

    let previous_treasury = config.treasury;
    config.treasury = new_treasury;

    emit!(TreasuryUpdated {
        previous_treasury,
        new_treasury,
    });

    Ok(())
}

pub fn handle_set_resolver(ctx: Context<UpdateConfig>, new_resolver: Pubkey) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require!(
        config.is_admin(&ctx.accounts.admin.key()),
        SolCallsError::Unauthorized
    );

    let vault_key = ctx.accounts.vault_authority.key();
    require!(
        new_resolver != Pubkey::default() && new_resolver != vault_key && new_resolver != crate::ID,
        SolCallsError::InvalidResolver
    );
    require!(
        !config.is_admin(&new_resolver),
        SolCallsError::ResolverCannotBeAdmin
    );

    let previous_resolver = config.resolver;
    config.resolver = new_resolver;

    emit!(ResolverUpdated {
        previous_resolver,
        new_resolver,
    });

    Ok(())
}
