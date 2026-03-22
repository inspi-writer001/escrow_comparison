use quasar_lang::prelude::*;
use quasar_spl::{AssociatedToken, AssociatedTokenProgram, Mint, Token, TokenCpi};

use crate::state::VaultConfig;

#[derive(Accounts)]
pub struct Make<'info> {
    pub payer: &'info mut Signer,

    #[account( 
        associated_token::mint = mint_a,
        associated_token::authority = payer,
    )]
    pub maker_ata_a: &'info mut Account<Token>,

    #[account( 
        associated_token::mint = mint_b,
        associated_token::authority = payer,
    )]
    pub maker_ata_b: &'info mut Account<Token>,

    pub mint_a: &'info Account<Mint>,
    pub mint_b: &'info Account<Mint>,

    #[account( 
        associated_token::mint = mint_a,
        associated_token::authority = vault_config,
    )]
    pub vault_a: &'info mut Account<AssociatedToken>,

    #[account(
        init_if_needed,
        seeds = [b"vault", payer],
        bump
    )]
    pub vault_config: &'info mut Account<VaultConfig>,
    pub system_program: &'info Program<System>,
    pub token_program: &'info Program<Token>,
    pub associated_token_program: &'info Program<AssociatedTokenProgram>
    // pub rent: &'info Sysvar<Rent>,
}

impl<'info> Make<'info> {
    #[inline(always)]
    pub fn make(&mut self, args: MakeArguments, bumps: MakeBumps) -> Result<(), ProgramError> {
        // let args = MakeArguments::from_bytes(&args); -- thsi was when I did `args: &[u8; MakeArguments::LEN]`
        self.token_program.transfer(
            self.maker_ata_a,
            self.vault_a,
            self.payer,
            u64::from_le_bytes(args.amount_token_b),
        );

        self.vault_config.set_inner(
            *self.payer.address(),
            u64::from_le_bytes(args.amount_to_receive_token_a),
            *self.mint_a.address(),
            *self.mint_b.address(),
            bumps.vault_config,
        );

        Ok(())
    }
}

#[derive(Clone, Copy)]
pub struct MakeArguments {
    pub amount_to_receive_token_a: [u8; 8],
    pub amount_token_b: [u8; 8],
}

impl MakeArguments {
    pub const LEN: usize = core::mem::size_of::<MakeArguments>();

    pub fn from_bytes(bytes: &[u8; Self::LEN]) -> Self {
        let mut amount_to_receive_token_a = [0u8; 8];
        amount_to_receive_token_a.copy_from_slice(&bytes[0..8]);

        let mut amount_token_b = [0u8; 8];
        amount_token_b.copy_from_slice(&bytes[8..16]);

        Self {
            amount_to_receive_token_a,
            amount_token_b,
        }
    }

    pub fn to_le_bytes(&self) -> [u8; Self::LEN] {
        let mut bytes = [0u8; Self::LEN];
        bytes[0..8].copy_from_slice(&self.amount_to_receive_token_a);
        bytes[8..16].copy_from_slice(&self.amount_token_b);
        bytes
    }
}

#[cfg(not(any(target_os = "solana", target_arch = "bpf")))]
use alloc::vec;

#[cfg(not(any(target_os = "solana", target_arch = "bpf")))]
impl quasar_lang::client::WriteBytes for MakeArguments {
    fn write_bytes(&self, buf: &mut vec::Vec<u8>) {
        self.amount_to_receive_token_a.write_bytes(buf);
        self.amount_token_b.write_bytes(buf);
    }
}
