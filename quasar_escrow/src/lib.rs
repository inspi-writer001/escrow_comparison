#![cfg_attr(not(test), no_std)]

use quasar_lang::prelude::*;

mod errors;
mod instructions;
mod state;
use instructions::*;

declare_id!("5LAs1TyjSXoYUT4KnSDqtQJoQ7A3zRMpzxqTdbmsB6QD");

#[program]
mod quasar_escrow {
    use super::*;

    #[instruction(discriminator = 0)]
    pub fn make(ctx: Ctx<Make>, args: MakeArguments) -> Result<(), ProgramError> {
        ctx.accounts.make(args, ctx.bumps)
    }
}

#[cfg(test)]
mod tests;
