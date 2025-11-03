use clmm_api::prelude::*;
use solana_program::{
    account_info::AccountInfo, entrypoint::ProgramResult, program_error::ProgramError,
    program_pack::Pack,
};
use spl_token::state::Account as TokenAccount;
use steel::*;

pub fn process_increase_liquidity(accounts: &[AccountInfo<'_>], data: &[u8]) -> ProgramResult {
    let args = IncreaseLiquidity::try_from_bytes(data)?;
    let liquidity = u64::from_le_bytes(args.liquidity);
    let token_max_a = u64::from_le_bytes(args.token_max_a);
    let token_max_b = u64::from_le_bytes(args.token_max_b);

    let [signer_info, position_info, pool_info, signer_vault_a_info, signer_vault_b_info, pool_vault_a_info, pool_vault_b_info, token_program_info, system_program_info] =
        accounts
    else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    signer_info.is_signer()?;

    if token_program_info.key != &spl_token::ID {
        return Err(ClmmError::InvalidAccount.into());
    }

    if system_program_info.key != &system_program::ID {
        return Err(ClmmError::InvalidAccount.into());
    }

    let position = position_pda(*pool_info.key, *signer_info.key);
    if position_info.key != &position.0 {
        return Err(ClmmError::InvalidAccount.into());
    }

    let position = position_info
        .is_writable()?
        .as_account_mut::<Position>(&clmm_api::ID)?;
    let pool = pool_info
        .is_writable()?
        .as_account_mut::<Pool>(&clmm_api::ID)?;

    let lower_sqrt_price = sqrt_price_from_tick_index(position.tick_lower_index)?;
    let upper_sqrt_price = sqrt_price_from_tick_index(position.tick_upper_index)?;

    let (delta_a, delta_b) = if pool.tick_current_index < position.tick_lower_index {
        (
            get_delta_a(liquidity, lower_sqrt_price, upper_sqrt_price, true)?,
            0,
        )
    } else if pool.tick_current_index < position.tick_upper_index {
        (
            get_delta_a(liquidity, pool.sqrt_price, upper_sqrt_price, true)?,
            get_delta_b(liquidity, lower_sqrt_price, pool.sqrt_price, true)?,
        )
    } else {
        (
            0,
            get_delta_b(liquidity, lower_sqrt_price, upper_sqrt_price, true)?,
        )
    };

    if delta_a > token_max_a {
        return Err(ClmmError::TokenMaxAmountExceeded.into());
    }

    if delta_b > token_max_b {
        return Err(ClmmError::TokenMaxAmountExceeded.into());
    }

    // Validate pool vault a
    let pool_vault_a = vault_pda(*pool_info.key, pool.token_mint_a);
    if pool_vault_a_info.key != &pool_vault_a.0 {
        return Err(ClmmError::InvalidAccount.into());
    }
    if pool.token_vault_a != *pool_vault_a_info.key {
        return Err(ClmmError::InvalidAccount.into());
    }
    let pool_vault_a_data = TokenAccount::unpack(&pool_vault_a_info.data.borrow())?;
    if pool_vault_a_data.owner != *pool_info.key {
        return Err(ClmmError::InvalidAccount.into());
    }
    if pool_vault_a_data.mint != pool.token_mint_a {
        return Err(ClmmError::InvalidAccount.into());
    }

    // Validate pool vault b
    let pool_vault_b = vault_pda(*pool_info.key, pool.token_mint_b);
    if pool_vault_b_info.key != &pool_vault_b.0 {
        return Err(ClmmError::InvalidAccount.into());
    }
    if pool.token_vault_b != *pool_vault_b_info.key {
        return Err(ClmmError::InvalidAccount.into());
    }
    let pool_vault_b_data = TokenAccount::unpack(&pool_vault_b_info.data.borrow())?;
    if pool_vault_b_data.owner != *pool_info.key {
        return Err(ClmmError::InvalidAccount.into());
    }
    if pool_vault_b_data.mint != pool.token_mint_b {
        return Err(ClmmError::InvalidAccount.into());
    }

    // Send tokens to pool
    transfer(
        signer_info,
        signer_vault_a_info,
        pool_vault_a_info,
        token_program_info,
        delta_a,
    )?;
    transfer(
        signer_info,
        signer_vault_b_info,
        pool_vault_b_info,
        token_program_info,
        delta_b,
    )?;

    // Update pool
    if pool.tick_current_index < position.tick_upper_index
        && pool.tick_current_index >= position.tick_lower_index
    {
        pool.liquidity += liquidity;
    }

    let lower_tick = pool.ticks.get(&position.tick_lower_index).unwrap(); // this has been checked in init_position instruction
    let upper_tick = pool.ticks.get(&position.tick_upper_index).unwrap(); // this has been checked in init_position instruction

    let next_lower_tick = get_next_tick_after_modifying_liquidity(
        &lower_tick,
        position.tick_lower_index,
        pool.tick_current_index,
        pool.fee_growth_global_a,
        pool.fee_growth_global_b,
        liquidity as i64,
        false,
    );
    let next_upper_tick = get_next_tick_after_modifying_liquidity(
        &upper_tick,
        position.tick_upper_index,
        pool.tick_current_index,
        pool.fee_growth_global_a,
        pool.fee_growth_global_b,
        liquidity as i64,
        true,
    );
    pool.ticks
        .insert(position.tick_lower_index, next_lower_tick);
    pool.ticks
        .insert(position.tick_upper_index, next_upper_tick);

    // Update position
    let prev_liquidity = position.liquidity;
    position.liquidity += liquidity;

    let (fee_growth_below_a, fee_growth_below_b) = if lower_tick.initialized == 0 {
        // By convention, when initializing a tick, all fees have been earned below the tick.
        (pool.fee_growth_global_a, pool.fee_growth_global_b)
    } else if pool.tick_current_index < position.tick_lower_index {
        (
            pool.fee_growth_global_a - lower_tick.fee_growth_outside_a,
            pool.fee_growth_global_b - lower_tick.fee_growth_outside_b,
        )
    } else {
        (
            lower_tick.fee_growth_outside_a,
            lower_tick.fee_growth_outside_b,
        )
    };

    let (fee_growth_above_a, fee_growth_above_b) = if upper_tick.initialized == 0 {
        // By convention, when initializing a tick, no fees have been earned above the tick.
        (0, 0)
    } else if pool.tick_current_index < position.tick_upper_index {
        (
            upper_tick.fee_growth_outside_a,
            upper_tick.fee_growth_outside_b,
        )
    } else {
        (
            pool.fee_growth_global_a - upper_tick.fee_growth_outside_a,
            pool.fee_growth_global_b - upper_tick.fee_growth_outside_b,
        )
    };

    let fee_growth_inside_a = pool.fee_growth_global_a - fee_growth_below_a - fee_growth_above_a;
    let fee_growth_inside_b = pool.fee_growth_global_b - fee_growth_below_b - fee_growth_above_b;

    let prev_fee_growth_checkpoint_a = position.fee_growth_checkpoint_a;
    let prev_fee_growth_checkpoint_b = position.fee_growth_checkpoint_b;
    position.fee_growth_checkpoint_a = fee_growth_inside_a;
    position.fee_growth_checkpoint_b = fee_growth_inside_b;

    let growth_delta_a = fee_growth_inside_a - prev_fee_growth_checkpoint_a;
    let growth_delta_b = fee_growth_inside_b - prev_fee_growth_checkpoint_b;

    let fee_delta_a = ((growth_delta_a * prev_liquidity) as f64) / Q64;
    let fee_delta_b = ((growth_delta_b * prev_liquidity) as f64) / Q64;

    position.fee_owed_a += fee_delta_a as u64;
    position.fee_owed_b += fee_delta_b as u64;

    Ok(())
}

fn get_next_tick_after_modifying_liquidity(
    tick: &Tick,
    tick_index: i64,
    tick_current_index: i64,
    fee_growth_global_a: u64,
    fee_growth_global_b: u64,
    liquidity_delta: i64,
    is_upper_tick: bool,
) -> Tick {
    if liquidity_delta == 0 {
        return tick.clone();
    }

    let liquidity_gross = tick.liquidity_gross + liquidity_delta as u64;
    if liquidity_gross == 0 {
        return Tick {
            initialized: 0,
            liquidity_net: 0,
            liquidity_gross: 0,
            fee_growth_outside_a: 0,
            fee_growth_outside_b: 0,
        };
    }

    let (fee_growth_outside_a, fee_growth_outside_b) = if tick.liquidity_gross == 0 {
        // By convention, assume all prior growth happened below the tick
        if tick_current_index >= tick_index {
            (fee_growth_global_a, fee_growth_global_b)
        } else {
            (0, 0)
        }
    } else {
        (tick.fee_growth_outside_a, tick.fee_growth_outside_b)
    };

    Tick {
        initialized: 1, // true
        liquidity_gross,
        liquidity_net: if is_upper_tick {
            tick.liquidity_net - liquidity_delta
        } else {
            tick.liquidity_net + liquidity_delta
        },
        fee_growth_outside_a,
        fee_growth_outside_b,
    }
}
