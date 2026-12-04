use anchor_lang::prelude::*;

use crate::constants::{
    MAX_BIO_LEN, MAX_NAME_LEN, MAX_PFP_HASH_LEN, MAX_X_USERNAME_LEN, PROFILE_SEED,
};
use crate::errors::SolCallsError;
use crate::events::{ProfileMinted, ProfileUpdated};
use crate::state::Profile;

#[derive(Accounts)]
pub struct MintProfile<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = 8 + Profile::INIT_SPACE,
        seeds = [PROFILE_SEED, authority.key().as_ref()],
        bump
    )]
    pub profile: Box<Account<'info, Profile>>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateProfile<'info> {
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [PROFILE_SEED, authority.key().as_ref()],
        bump = profile.bump,
        has_one = authority
    )]
    pub profile: Box<Account<'info, Profile>>,
}

pub fn handle_mint_profile(
    ctx: Context<MintProfile>,
    name: String,
    bio: String,
    pfp_hash: String,
    x_username: String,
) -> Result<()> {
    validate_profile_fields(&name, &bio, &pfp_hash, &x_username)?;

    let now = Clock::get()?.unix_timestamp;
    let authority_key = ctx.accounts.authority.key();
    let profile = &mut ctx.accounts.profile;

    profile.authority = authority_key;
    profile.minted_at = now;
    profile.bump = ctx.bumps.profile;
    profile.name = name.clone();
    profile.bio = bio;
    profile.pfp_hash = pfp_hash;
    profile.x_username = x_username;

    emit!(ProfileMinted {
        wallet: authority_key,
        name,
        minted_at: now,
    });

    Ok(())
}

pub fn handle_update_profile(
    ctx: Context<UpdateProfile>,
    name: String,
    bio: String,
    pfp_hash: String,
    x_username: String,
) -> Result<()> {
    validate_profile_fields(&name, &bio, &pfp_hash, &x_username)?;

    let profile = &mut ctx.accounts.profile;
    profile.name = name.clone();
    profile.bio = bio;
    profile.pfp_hash = pfp_hash;
    profile.x_username = x_username;

    emit!(ProfileUpdated {
        wallet: ctx.accounts.authority.key(),
        name,
    });

    Ok(())
}

fn validate_profile_fields(
    name: &str,
    bio: &str,
    pfp_hash: &str,
    x_username: &str,
) -> Result<()> {
    require!(!name.is_empty(), SolCallsError::NameRequired);
    require!(name.len() <= MAX_NAME_LEN, SolCallsError::NameTooLong);
    require!(bio.len() <= MAX_BIO_LEN, SolCallsError::BioTooLong);
    require!(
        pfp_hash.len() <= MAX_PFP_HASH_LEN,
        SolCallsError::PfpHashTooLong
    );
    require!(
        x_username.len() <= MAX_X_USERNAME_LEN,
        SolCallsError::XUsernameTooLong
    );
    Ok(())
}
