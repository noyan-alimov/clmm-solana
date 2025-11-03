use steel::*;

use crate::prelude::*;

pub fn init_pool(
    tick_spacing: u64,
    fee_rate: u64,
    protocol_fee_rate: u64,
    initial_sqrt_price: u64,
    signer: Pubkey,
    token_mint_a: Pubkey,
    token_mint_b: Pubkey,
) -> Instruction {
    let pool = pool_pda(token_mint_a, token_mint_b).0;
    Instruction {
        program_id: crate::ID,
        accounts: vec![
            AccountMeta::new(signer, true),
            AccountMeta::new(pool, false),
            AccountMeta::new_readonly(token_mint_a, false),
            AccountMeta::new_readonly(token_mint_b, false),
            AccountMeta::new(vault_pda(pool, token_mint_a).0, false),
            AccountMeta::new(vault_pda(pool, token_mint_b).0, false),
            AccountMeta::new_readonly(spl_token::ID, false),
            AccountMeta::new_readonly(system_program::ID, false),
        ],
        data: InitPool {
            tick_spacing: tick_spacing.to_le_bytes(),
            fee_rate: fee_rate.to_le_bytes(),
            protocol_fee_rate: protocol_fee_rate.to_le_bytes(),
            initial_sqrt_price: initial_sqrt_price.to_le_bytes(),
        }
        .to_bytes(),
    }
}

pub fn init_position(
    tick_lower_index: i64,
    tick_upper_index: i64,
    signer: Pubkey,
    token_mint_a: Pubkey,
    token_mint_b: Pubkey,
) -> Instruction {
    let pool = pool_pda(token_mint_a, token_mint_b).0;
    Instruction {
        program_id: crate::ID,
        accounts: vec![
            AccountMeta::new(signer, true),
            AccountMeta::new(position_pda(pool, signer).0, false),
            AccountMeta::new_readonly(pool, false),
            AccountMeta::new_readonly(system_program::ID, false),
        ],
        data: InitPosition {
            tick_lower_index: tick_lower_index.to_le_bytes(),
            tick_upper_index: tick_upper_index.to_le_bytes(),
        }
        .to_bytes(),
    }
}

pub fn increase_liquidity(
    liquidity: u64,
    token_max_a: u64,
    token_max_b: u64,
    signer: Pubkey,
    signer_vault_a: Pubkey,
    signer_vault_b: Pubkey,
    token_mint_a: Pubkey,
    token_mint_b: Pubkey,
) -> Instruction {
    let pool = pool_pda(token_mint_a, token_mint_b).0;
    Instruction {
        program_id: crate::ID,
        accounts: vec![
            AccountMeta::new(signer, true),
            AccountMeta::new(position_pda(pool, signer).0, false),
            AccountMeta::new(pool, false),
            AccountMeta::new(signer_vault_a, false),
            AccountMeta::new(signer_vault_b, false),
            AccountMeta::new(vault_pda(pool, token_mint_a).0, false),
            AccountMeta::new(vault_pda(pool, token_mint_b).0, false),
            AccountMeta::new_readonly(spl_token::ID, false),
            AccountMeta::new_readonly(system_program::ID, false),
        ],
        data: IncreaseLiquidity {
            liquidity: liquidity.to_le_bytes(),
            token_max_a: token_max_a.to_le_bytes(),
            token_max_b: token_max_b.to_le_bytes(),
        }
        .to_bytes(),
    }
}

pub fn swap(
    input_amount: u64,
    min_output_amount: u64,
    a_to_b: bool,
    signer: Pubkey,
    signer_vault_a: Pubkey,
    signer_vault_b: Pubkey,
    token_mint_a: Pubkey,
    token_mint_b: Pubkey,
) -> Instruction {
    let pool = pool_pda(token_mint_a, token_mint_b).0;
    Instruction {
        program_id: crate::ID,
        accounts: vec![
            AccountMeta::new(signer, true),
            AccountMeta::new(pool, false),
            AccountMeta::new(signer_vault_a, false),
            AccountMeta::new(signer_vault_b, false),
            AccountMeta::new(vault_pda(pool, token_mint_a).0, false),
            AccountMeta::new(vault_pda(pool, token_mint_b).0, false),
            AccountMeta::new_readonly(spl_token::ID, false),
            AccountMeta::new_readonly(system_program::ID, false),
        ],
        data: Swap {
            input_amount: input_amount.to_le_bytes(),
            min_output_amount: min_output_amount.to_le_bytes(),
            a_to_b: if a_to_b { 1 as u8 } else { 0 as u8 }.to_le_bytes(),
        }
        .to_bytes(),
    }
}
