use quasar_lang::prelude::*;

#[account(discriminator = 1)]
pub struct VaultConfig {
    pub authority: Address,
    pub amount_to_receive_token_a: u64,
    pub mint_a: Address,
    pub mint_b: Address,
    pub bumos: u8,
}
