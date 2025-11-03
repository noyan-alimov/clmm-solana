use clmm_api::prelude::*;
use solana_program::{
    account_info::AccountInfo, entrypoint::ProgramResult, program::invoke,
    program_error::ProgramError, program_pack::Pack,
};
use spl_associated_token_account::tools::account::create_pda_account;
use spl_token::{
    instruction::initialize_account3,
    state::{Account as TokenAccount, Mint},
};
use steel::*;

pub fn process_init_pool(accounts: &[AccountInfo<'_>], data: &[u8]) -> ProgramResult {
    let args = InitPool::try_from_bytes(data)?;
    let tick_spacing = u64::from_le_bytes(args.tick_spacing);
    let fee_rate = u64::from_le_bytes(args.fee_rate);
    let protocol_fee_rate = u64::from_le_bytes(args.protocol_fee_rate);
    let initial_sqrt_price = u64::from_le_bytes(args.initial_sqrt_price);

    let [signer_info, pool_info, token_mint_a_info, token_mint_b_info, pool_vault_a_info, pool_vault_b_info, token_program_info, system_program_info] =
        accounts
    else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Validate accounts
    signer_info.is_signer()?;

    pool_info.is_writable()?.has_seeds(
        &[
            POOL,
            token_mint_a_info.key.as_ref(),
            token_mint_b_info.key.as_ref(),
        ],
        &clmm_api::ID,
    )?;

    if token_mint_a_info.owner != token_program_info.key {
        return Err(ClmmError::InvalidAccount.into());
    }
    Mint::unpack(&token_mint_a_info.data.borrow())
        .map_err(|_| ProgramError::from(ClmmError::InvalidAccount))?;

    if token_mint_b_info.owner != token_program_info.key {
        return Err(ClmmError::InvalidAccount.into());
    }
    Mint::unpack(&token_mint_b_info.data.borrow())
        .map_err(|_| ProgramError::from(ClmmError::InvalidAccount))?;

    let token_vault_a = vault_pda(*pool_info.key, *token_mint_a_info.key);
    if pool_vault_a_info.key != &token_vault_a.0 {
        return Err(ClmmError::InvalidAccount.into());
    }

    let token_vault_b = vault_pda(*pool_info.key, *token_mint_b_info.key);
    if pool_vault_b_info.key != &token_vault_b.0 {
        return Err(ClmmError::InvalidAccount.into());
    }

    if token_program_info.key != &spl_token::ID {
        return Err(ClmmError::InvalidAccount.into());
    }

    if system_program_info.key != &system_program::ID {
        return Err(ClmmError::InvalidAccount.into());
    }

    // Initialize vaults
    let rent = sysvar::rent::Rent::get()?;

    create_pda_account(
        signer_info,
        &rent,
        TokenAccount::LEN,
        token_program_info.key,
        system_program_info,
        pool_vault_a_info,
        &[
            &VAULT[..],
            pool_info.key.as_ref(),
            token_mint_a_info.key.as_ref(),
            &[token_vault_a.1],
        ],
    )?;
    invoke(
        &initialize_account3(
            token_program_info.key,
            pool_vault_a_info.key,
            token_mint_a_info.key,
            pool_info.key,
        )?,
        &[
            pool_vault_a_info.clone(),
            token_mint_a_info.clone(),
            token_program_info.clone(),
        ],
    )?;

    create_pda_account(
        signer_info,
        &rent,
        TokenAccount::LEN,
        token_program_info.key,
        system_program_info,
        pool_vault_b_info,
        &[
            &VAULT[..],
            pool_info.key.as_ref(),
            token_mint_b_info.key.as_ref(),
            &[token_vault_b.1],
        ],
    )?;
    invoke(
        &initialize_account3(
            token_program_info.key,
            pool_vault_b_info.key,
            token_mint_b_info.key,
            pool_info.key,
        )?,
        &[
            pool_vault_b_info.clone(),
            token_mint_b_info.clone(),
            token_program_info.clone(),
        ],
    )?;

    // Initialize pool
    create_program_account::<Pool>(
        pool_info,
        system_program_info,
        signer_info,
        &clmm_api::ID,
        &[
            POOL,
            token_mint_a_info.key.as_ref(),
            token_mint_b_info.key.as_ref(),
        ],
    )?;

    let pool = pool_info.as_account_mut::<Pool>(&clmm_api::ID)?;
    pool.tick_spacing = tick_spacing;
    pool.fee_rate = fee_rate;
    pool.protocol_fee_rate = protocol_fee_rate;
    pool.liquidity = 0;
    pool.sqrt_price = initial_sqrt_price;
    pool.tick_current_index = tick_index_from_sqrt_price(initial_sqrt_price);
    pool.token_mint_a = *token_mint_a_info.key;
    pool.token_mint_b = *token_mint_b_info.key;
    pool.token_vault_a = token_vault_a.0;
    pool.token_vault_b = token_vault_b.0;
    pool.fee_growth_global_a = 0;
    pool.fee_growth_global_b = 0;
    pool.protocol_fee_owed_a = 0;
    pool.protocol_fee_owed_b = 0;
    pool.ticks = [Tick {
        initialized: 0,
        liquidity_net: 0,
        liquidity_gross: 0,
        fee_growth_outside_a: 0,
        fee_growth_outside_b: 0,
    }; MAX_TICKS];

    Ok(())
}
