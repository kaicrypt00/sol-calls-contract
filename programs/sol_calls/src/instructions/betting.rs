use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, TransferChecked};

use crate::constants::{
    BET_SEED, BPS_DENOMINATOR, CONFIG_SEED, MIN_BET, PREDICTION_SEED, PROTOCOL_FEE_BPS, SIDE_NO,
    SIDE_YES, STATS_SEED, USDC_DECIMALS, VAULT_SEED,
};
use crate::errors::SolCallsError;
use crate::events::{BetPlaced, RefundClaimed, WinningsClaimed};
use crate::state::{Bet, Config, Prediction, PredictionStatus, UserStats};

#[derive(Accounts)]
pub struct PlaceBet<'info> {
    #[account(mut)]
    pub bettor: Signer<'info>,

    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Box<Account<'info, Config>>,

    #[account(
        mut,
        seeds = [PREDICTION_SEED, prediction.id.to_le_bytes().as_ref()],
        bump = prediction.bump
    )]
    pub prediction: Box<Account<'info, Prediction>>,

    #[account(
        init,
        payer = bettor,
        space = 8 + Bet::INIT_SPACE,
        seeds = [BET_SEED, prediction.key().as_ref(), bettor.key().as_ref()],
        bump
    )]
    pub bet: Box<Account<'info, Bet>>,

    // Safe use of init_if_needed: UserStats holds only monotonically incremented counters.
    #[account(
        init_if_needed,
        payer = bettor,
        space = 8 + UserStats::INIT_SPACE,
        seeds = [STATS_SEED, bettor.key().as_ref()],
        bump
    )]
    pub stats: Box<Account<'info, UserStats>>,

    #[account(address = config.usdc_mint)]
    pub usdc_mint: Box<Account<'info, Mint>>,

    #[account(
        mut,
        token::mint = usdc_mint,
        token::authority = bettor
    )]
    pub bettor_usdc: Box<Account<'info, TokenAccount>>,

    /// CHECK: PDA with no data; acts solely as the authority for the vault USDC ATA.
    #[account(seeds = [VAULT_SEED], bump = config.vault_bump)]
    pub vault_authority: UncheckedAccount<'info>,

    #[account(
        mut,
        associated_token::mint = usdc_mint,
        associated_token::authority = vault_authority
    )]
    pub vault_usdc: Box<Account<'info, TokenAccount>>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ClaimWinnings<'info> {
    pub bettor: Signer<'info>,

    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Box<Account<'info, Config>>,

    #[account(
        seeds = [PREDICTION_SEED, prediction.id.to_le_bytes().as_ref()],
        bump = prediction.bump
    )]
    pub prediction: Box<Account<'info, Prediction>>,

    #[account(
        mut,
        seeds = [BET_SEED, prediction.key().as_ref(), bettor.key().as_ref()],
        bump = bet.bump,
        has_one = bettor,
        has_one = prediction
    )]
    pub bet: Box<Account<'info, Bet>>,

    #[account(address = config.usdc_mint)]
    pub usdc_mint: Box<Account<'info, Mint>>,

    #[account(
        mut,
        token::mint = usdc_mint,
        token::authority = bettor
    )]
    pub bettor_usdc: Box<Account<'info, TokenAccount>>,

    /// CHECK: Validated directly against config.treasury to derive its canonical USDC ATA.
    #[account(address = config.treasury)]
    pub treasury: UncheckedAccount<'info>,

    #[account(
        mut,
        dup,
        associated_token::mint = usdc_mint,
        associated_token::authority = treasury
    )]
    pub treasury_usdc: Box<Account<'info, TokenAccount>>,

    /// CHECK: PDA with no data; signs outbound USDC transfers from the vault ATA.
    #[account(seeds = [VAULT_SEED], bump = config.vault_bump)]
    pub vault_authority: UncheckedAccount<'info>,

    #[account(
        mut,
        associated_token::mint = usdc_mint,
        associated_token::authority = vault_authority
    )]
    pub vault_usdc: Box<Account<'info, TokenAccount>>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct ClaimRefund<'info> {
    pub bettor: Signer<'info>,

    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Box<Account<'info, Config>>,

    #[account(
        seeds = [PREDICTION_SEED, prediction.id.to_le_bytes().as_ref()],
        bump = prediction.bump
    )]
    pub prediction: Box<Account<'info, Prediction>>,

    #[account(
        mut,
        seeds = [BET_SEED, prediction.key().as_ref(), bettor.key().as_ref()],
        bump = bet.bump,
        has_one = bettor,
        has_one = prediction
    )]
    pub bet: Box<Account<'info, Bet>>,

    #[account(address = config.usdc_mint)]
    pub usdc_mint: Box<Account<'info, Mint>>,

    #[account(
        mut,
        token::mint = usdc_mint,
        token::authority = bettor
    )]
    pub bettor_usdc: Box<Account<'info, TokenAccount>>,

    /// CHECK: PDA with no data; signs outbound USDC refunds from the vault ATA.
    #[account(seeds = [VAULT_SEED], bump = config.vault_bump)]
    pub vault_authority: UncheckedAccount<'info>,

    #[account(
        mut,
        associated_token::mint = usdc_mint,
        associated_token::authority = vault_authority
    )]
    pub vault_usdc: Box<Account<'info, TokenAccount>>,

    pub token_program: Program<'info, Token>,
}

pub fn handle_place_bet(ctx: Context<PlaceBet>, side: u8, amount: u64) -> Result<()> {
    require!(
        side == SIDE_YES || side == SIDE_NO,
        SolCallsError::InvalidSide
    );
    require!(amount >= MIN_BET, SolCallsError::BelowMinBet);
    require!(
        ctx.accounts.bettor_usdc.key() != ctx.accounts.vault_usdc.key(),
        SolCallsError::DuplicateTokenAccount
    );

    let prediction = &mut ctx.accounts.prediction;
    require!(
        prediction.status == PredictionStatus::Open,
        SolCallsError::PredictionNotOpen
    );

    let now = Clock::get()?.unix_timestamp;
    require!(now < prediction.deadline, SolCallsError::DeadlinePassed);

    let bettor_key = ctx.accounts.bettor.key();
    let stats = &mut ctx.accounts.stats;
    if stats.user == Pubkey::default() {
        stats.user = bettor_key;
        stats.bump = ctx.bumps.stats;
    } else {
        require_keys_eq!(stats.user, bettor_key, SolCallsError::Unauthorized);
    }

    let bet = &mut ctx.accounts.bet;
    bet.prediction = prediction.key();
    bet.bettor = bettor_key;
    bet.side = side;
    bet.amount = amount;
    bet.claimed = false;
    bet.bump = ctx.bumps.bet;

    prediction.total_bettors = prediction
        .total_bettors
        .checked_add(1)
        .ok_or(SolCallsError::MathOverflow)?;
    stats.bet_count = stats
        .bet_count
        .checked_add(1)
        .ok_or(SolCallsError::MathOverflow)?;

    if side == SIDE_YES {
        prediction.yes_pool = prediction
            .yes_pool
            .checked_add(amount)
            .ok_or(SolCallsError::MathOverflow)?;
    } else {
        prediction.no_pool = prediction
            .no_pool
            .checked_add(amount)
            .ok_or(SolCallsError::MathOverflow)?;
    }

    let cpi_accounts = TransferChecked {
        from: ctx.accounts.bettor_usdc.to_account_info(),
        mint: ctx.accounts.usdc_mint.to_account_info(),
        to: ctx.accounts.vault_usdc.to_account_info(),
        authority: ctx.accounts.bettor.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(Token::id(), cpi_accounts);
    token::transfer_checked(cpi_ctx, amount, USDC_DECIMALS)?;

    emit!(BetPlaced {
        prediction_id: prediction.id,
        bettor: bettor_key,
        side,
        amount,
    });

    Ok(())
}

pub fn handle_claim_winnings(ctx: Context<ClaimWinnings>) -> Result<()> {
    let prediction = &ctx.accounts.prediction;
    require!(
        prediction.status == PredictionStatus::YesWins
            || prediction.status == PredictionStatus::NoWins,
        SolCallsError::NotSettledYet
    );
    require!(
        ctx.accounts.vault_usdc.key() != ctx.accounts.bettor_usdc.key()
            && ctx.accounts.vault_usdc.key() != ctx.accounts.treasury_usdc.key(),
        SolCallsError::DuplicateTokenAccount
    );

    let bet = &mut ctx.accounts.bet;
    require!(!bet.claimed, SolCallsError::AlreadyClaimed);

    let winning_side = if prediction.status == PredictionStatus::YesWins {
        SIDE_YES
    } else {
        SIDE_NO
    };
    require!(bet.side == winning_side, SolCallsError::NotWinningSide);

    let (gross_payout, fee, net_payout) =
        compute_claim(bet.amount, winning_side, prediction)?;
    require!(gross_payout > 0, SolCallsError::NothingToClaim);

    // Mark claimed before CPIs.
    bet.claimed = true;

    let vault_bump = ctx.accounts.config.vault_bump;
    if net_payout > 0 {
        transfer_from_vault(
            &ctx.accounts.vault_usdc,
            &ctx.accounts.usdc_mint,
            &ctx.accounts.bettor_usdc,
            &ctx.accounts.vault_authority,
            vault_bump,
            net_payout,
        )?;
    }

    if fee > 0 {
        transfer_from_vault(
            &ctx.accounts.vault_usdc,
            &ctx.accounts.usdc_mint,
            &ctx.accounts.treasury_usdc,
            &ctx.accounts.vault_authority,
            vault_bump,
            fee,
        )?;
    }

    emit!(WinningsClaimed {
        prediction_id: prediction.id,
        bettor: ctx.accounts.bettor.key(),
        payout: net_payout,
        fee,
    });

    Ok(())
}

pub fn handle_claim_refund(ctx: Context<ClaimRefund>) -> Result<()> {
    let prediction = &ctx.accounts.prediction;
    require!(
        prediction.status == PredictionStatus::Refunded,
        SolCallsError::NotRefunded
    );
    require!(
        ctx.accounts.vault_usdc.key() != ctx.accounts.bettor_usdc.key(),
        SolCallsError::DuplicateTokenAccount
    );

    let bet = &mut ctx.accounts.bet;
    require!(!bet.claimed, SolCallsError::AlreadyClaimed);

    let refund_amount = bet.amount;
    require!(refund_amount > 0, SolCallsError::NothingToClaim);

    // Mark claimed before CPI.
    bet.claimed = true;

    transfer_from_vault(
        &ctx.accounts.vault_usdc,
        &ctx.accounts.usdc_mint,
        &ctx.accounts.bettor_usdc,
        &ctx.accounts.vault_authority,
        ctx.accounts.config.vault_bump,
        refund_amount,
    )?;

    emit!(RefundClaimed {
        prediction_id: prediction.id,
        bettor: ctx.accounts.bettor.key(),
        amount: refund_amount,
    });

    Ok(())
}

/// Computes `(gross_payout, fee, net_payout)` with u128 intermediate math and floor rounding.
fn compute_claim(
    bet_amount: u64,
    winning_side: u8,
    prediction: &Prediction,
) -> Result<(u64, u64, u64)> {
    let winning_pool = if winning_side == SIDE_YES {
        prediction.yes_pool
    } else {
        prediction.no_pool
    };
    if winning_pool == 0 {
        return Ok((0, 0, 0));
    }

    let total_pool = prediction
        .yes_pool
        .checked_add(prediction.no_pool)
        .ok_or(SolCallsError::MathOverflow)?;

    let gross_u128 = (bet_amount as u128)
        .checked_mul(total_pool as u128)
        .ok_or(SolCallsError::MathOverflow)?
        .checked_div(winning_pool as u128)
        .ok_or(SolCallsError::MathOverflow)?;
    let gross_payout = u64::try_from(gross_u128).map_err(|_| SolCallsError::MathOverflow)?;

    let profit = gross_payout.saturating_sub(bet_amount);
    let fee_u128 = (profit as u128)
        .checked_mul(PROTOCOL_FEE_BPS as u128)
        .ok_or(SolCallsError::MathOverflow)?
        .checked_div(BPS_DENOMINATOR as u128)
        .ok_or(SolCallsError::MathOverflow)?;
    let fee = u64::try_from(fee_u128).map_err(|_| SolCallsError::MathOverflow)?;
    let net_payout = gross_payout
        .checked_sub(fee)
        .ok_or(SolCallsError::MathOverflow)?;

    Ok((gross_payout, fee, net_payout))
}

fn transfer_from_vault<'info>(
    vault_usdc: &Account<'info, TokenAccount>,
    usdc_mint: &Account<'info, Mint>,
    destination_usdc: &Account<'info, TokenAccount>,
    vault_authority: &UncheckedAccount<'info>,
    vault_bump: u8,
    amount: u64,
) -> Result<()> {
    let signer_seeds: &[&[&[u8]]] = &[&[VAULT_SEED, &[vault_bump]]];
    let cpi_accounts = TransferChecked {
        from: vault_usdc.to_account_info(),
        mint: usdc_mint.to_account_info(),
        to: destination_usdc.to_account_info(),
        authority: vault_authority.to_account_info(),
    };
    let cpi_ctx = CpiContext::new_with_signer(Token::id(), cpi_accounts, signer_seeds);
    token::transfer_checked(cpi_ctx, amount, USDC_DECIMALS)
}
