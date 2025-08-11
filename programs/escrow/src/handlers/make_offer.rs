use anchor_lang::prelude::*;
use crate::{error::ErrorCode, state::Offer};
use super::shared::transfer_tokens;
use anchor_spl::{
    associated_token::AssociatedToken, token::accessor::authority, token_interface::{Mint, TokenAccount, TokenInterface}
};

#[derive(Accounts)]
#[instruction(id: u64)]
pub struct MakeOffer<'info> {
    // MakeOffer (in capitals) is a struct of names accounts that the
    // make_offer() function will use.
    pub associated_token_program: Program<'info, AssociatedToken>,

    pub token_program: Interface<'info, TokenInterface>,

    pub system_program: Program<'info, System>,

    #[account(mut)]
    pub maker: Signer<'info>,

    pub token_mint_a: InterfaceAccount<'info, Mint>,

    pub token_mint_b: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = token_mint_a,
        associated_token::authority = maker,
        associated_token::token_program = token_program
    )]
    pub maker_token_account_a: InterfaceAccount<'info, TokenAccount>,

    #[account(
        init,
        payer = maker,
        space = Offer::DISCRIMINATOR.len() + Offer::INIT_SPACE,
        seeds = [b"offer", id.to_le_bytes().as_ref()],
        bump
    )]
    pub offer: Account<'info,Offer>,

    #[account(
        init,
        payer = maker,
        associated_token::mint = token_mint_a,
        associated_token::authority = offer,
        associated_token::token_program = token_program
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    
}

// Handle the make offer instruction by:
// 1. Moving the tokens from the maker's ATA to the vault
// 2. Saving the details of the offer to the offer account
pub fn make_offer(
    _context: Context<MakeOffer>,
    id: u64,
    token_a_offered_amount: u64,
    token_b_wanted_amount: u64,
    ) -> Result<()> {
        require!(token_a_offered_amount > 0, ErrorCode::InvalidAmount);
        require!(token_b_wanted_amount > 0, ErrorCode::InvalidAmount);

        require!(
            _context.accounts.token_mint_a.key() != _context.accounts.token_mint_b.key(),
            ErrorCode::InvalidTokenMint
        );

        transfer_tokens(
            &_context.accounts.maker_token_account_a,
            &_context.accounts.vault,
            &token_a_offered_amount,
            &_context.accounts.token_mint_a,
            &_context.accounts.maker.to_account_info(),
            &_context.accounts.token_program,
            None,
        )
        .map_err(|_|ErrorCode::InsufficientMakerBalance)?;

        _context.accounts.offer.set_inner(Offer {
            id,
            maker: _context.accounts.maker.key(),
            token_mint_a: _context.accounts.token_mint_a.key(),
            token_mint_b: _context.accounts.token_mint_b.key(),
            token_b_wanted_amount,
            bump: _context.bumps.offer,
        });
    Ok(())
}