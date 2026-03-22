use solana_instruction::{AccountMeta, Instruction};
extern crate std;

use quasar_lang::prelude::SYSTEM_PROGRAM_ID;
use quasar_spl::ATA_PROGRAM_ID;
use quasar_svm::{
    token::{create_keyed_associated_token_account, create_keyed_mint_account, Mint},
    Account, Pubkey, QuasarSvm, SPL_ASSOCIATED_TOKEN_PROGRAM_ID, SPL_TOKEN_PROGRAM_ID,
};
use solana_address::Address;

// use quasar_escrow_client::MakeInstruction;
use solana_keypair::{Keypair, Signer};

use crate::instructions::MakeArguments;

fn setup() -> (QuasarSvm, ReusableState) {
    let elf = include_bytes!("../target/deploy/quasar_escrow.so");
    let mut svm = QuasarSvm::new()
        .with_program(&Pubkey::from(crate::ID), elf)
        .with_token_program()
        .with_associated_token_program();

    let mint_addr_a = Address::new_unique();
    let mint_addr_b = Address::new_unique();
    let payer = Keypair::new();

    // svm.airdrop(&payer.pubkey(), 100_000_00);

    let mint_a = create_keyed_mint_account(
        &mint_addr_a,
        &Mint {
            mint_authority: Some(payer.pubkey()).into(),
            supply: 10_000_000,
            decimals: 6,
            is_initialized: true,
            freeze_authority: Some(payer.pubkey()).into(),
        },
    );

    let mint_b = create_keyed_mint_account(
        &mint_addr_b,
        &Mint {
            mint_authority: Some(payer.pubkey()).into(),
            supply: 10_000_000,
            decimals: 6,
            is_initialized: true,
            freeze_authority: Some(payer.pubkey()).into(),
        },
    );

    println!("Mint A: {}", mint_addr_a);
    println!("Mint B: {}", mint_addr_b);

    // Manually derive ATA address using PDA
    let (maker_ata_a, _bump) = Pubkey::find_program_address(
        &[
            payer.pubkey().as_ref(),
            SPL_TOKEN_PROGRAM_ID.as_ref(),
            mint_addr_a.as_ref(),
        ],
        &SPL_ASSOCIATED_TOKEN_PROGRAM_ID,
    );

    let (maker_ata_b, _bump) = Pubkey::find_program_address(
        &[
            payer.pubkey().as_ref(),
            SPL_TOKEN_PROGRAM_ID.as_ref(),
            mint_addr_b.as_ref(),
        ],
        &SPL_ASSOCIATED_TOKEN_PROGRAM_ID,
    );

    let vault = Pubkey::find_program_address(&[b"vault", payer.pubkey().as_ref()], &crate::ID);

    let (vault_ata_a, _bump) = Pubkey::find_program_address(
        &[
            vault.0.as_ref(),
            SPL_TOKEN_PROGRAM_ID.as_ref(),
            mint_addr_a.as_ref(),
        ],
        &SPL_ASSOCIATED_TOKEN_PROGRAM_ID,
    );

    (
        svm,
        ReusableState {
            mint_a: mint_a,
            mint_b: mint_b,
            maker_ata_a,
            maker_ata_b,
            vault_a: vault_ata_a,
            vault_config: vault,
            ata_program: ATA_PROGRAM_ID,
            token_program: SPL_TOKEN_PROGRAM_ID,
            system_program: SYSTEM_PROGRAM_ID,
            maker: payer,
        },
    )
}

// #[derive(Clone, Copy)]
pub struct ReusableState {
    pub mint_a: Account,
    pub mint_b: Account,
    pub maker_ata_a: Pubkey,
    pub maker_ata_b: Pubkey,
    pub vault_a: Pubkey,
    pub ata_program: Pubkey,
    pub token_program: Pubkey,
    pub system_program: Pubkey,
    pub vault_config: (Pubkey, u8),
    pub maker: Keypair,
}

#[test]
fn test_initialize() {
    let (mut svm, reusable_state): (QuasarSvm, ReusableState) = setup();

    let ReusableState {
        ata_program: _ata_program,
        maker,
        maker_ata_a,
        maker_ata_b,
        mint_a,
        mint_b,
        system_program: _system_program,
        token_program,
        vault_a,
        vault_config,
    } = reusable_state;

    // let instruction: Instruction = MakeInstruction {
    //     payer: maker.pubkey(),
    //     system_program: Address::from(quasar_svm::system_program::ID.to_bytes()),
    //     mint_a: mint_a.address,
    //     mint_b: mint_b.address,
    //     maker_ata_a,
    //     maker_ata_b,
    //     vault_a,
    //     vault_config: vault_config.0,
    //     token_program,
    //     args: MakeArguments {
    //         amount_to_receive_token_a: 10_000u64.to_le_bytes(),
    //         amount_token_b: 100u64.to_le_bytes(),
    //     }
    //     .to_bytes(),
    // }
    // .into();

    let args = MakeArguments {
        amount_to_receive_token_a: 10_000u64.to_le_bytes(),
        amount_token_b: 100u64.to_le_bytes(),
    };

    let instruction = Instruction {
        program_id: crate::ID,
        accounts: vec![
            AccountMeta::new(maker.pubkey(), true),
            AccountMeta::new(maker_ata_a, false),
            AccountMeta::new(maker_ata_b, false),
            AccountMeta::new_readonly(mint_a.address, false),
            AccountMeta::new_readonly(mint_b.address, false),
            AccountMeta::new(vault_a, false),
            AccountMeta::new(vault_config.0, false),
            AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
            AccountMeta::new_readonly(token_program, false),
            AccountMeta::new_readonly(SPL_ASSOCIATED_TOKEN_PROGRAM_ID, false),
        ],
        data: {
            let mut data = vec![0]; // discriminator for `make`
            data.extend_from_slice(&args.to_le_bytes());
            data
        },
    };

    let maker_account = Account {
        address: maker.pubkey(),
        executable: false,
        data: vec![],
        lamports: 1_000_000_000,
        owner: quasar_svm::system_program::ID,
    };

    let maker_ata_a_account =
        create_keyed_associated_token_account(&maker.pubkey(), &mint_a.address, 10_000_000);

    let maker_ata_b_account =
        create_keyed_associated_token_account(&maker.pubkey(), &mint_b.address, 0);

    let vault_a_account =
        create_keyed_associated_token_account(&vault_config.0, &mint_a.address, 0);

    let vault_config_account = Account {
        address: vault_config.0,
        executable: false,
        data: vec![],
        lamports: 0,
        owner: quasar_svm::system_program::ID,
    };

    let result = svm.process_instruction(
        &instruction,
        &[
            maker_account,
            maker_ata_a_account,
            maker_ata_b_account,
            mint_a,
            mint_b,
            vault_a_account,
            vault_config_account,
        ],
    );

    println!("make consumed {:?}CUs", result.compute_units_consumed);

    result.assert_success();
}

// #[instruction(discriminator = 0)]
// pub fn make(ctx: Ctx<Make>, args: [u8; MakeArguments::LEN]) -> Result<(), ProgramError> {
//     ctx.accounts.make(&args, ctx.bumps)
// }
