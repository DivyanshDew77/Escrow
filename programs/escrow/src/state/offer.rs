use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Offer {
    // Details of the offer made, e.g. what who made it and what they want in return.
    pub id: u64,

    pub maker : Pubkey,

    pub token_mint_a: Pubkey,

    pub token_mint_b: Pubkey,

    pub token_b_wanted_amount: u64,

    pub bump: u8,
}
