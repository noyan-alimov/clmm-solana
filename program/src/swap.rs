use clmm_api::prelude::*;
use solana_program::{
    account_info::AccountInfo, entrypoint::ProgramResult, program_error::ProgramError,
    program_pack::Pack,
};
use spl_token::state::Account as TokenAccount;
use steel::*;

pub fn process_swap(accounts: &[AccountInfo<'_>], data: &[u8]) -> ProgramResult {
    let args = Swap::try_from_bytes(data)?;
    let input_amount = u64::from_le_bytes(args.input_amount);
    let min_output_amount = u64::from_le_bytes(args.min_output_amount);
    let a_to_b = u8::from_le_bytes(args.a_to_b);
    let a_to_b = a_to_b == 1;

    let [signer_info, pool_info, signer_vault_a_info, signer_vault_b_info, pool_vault_a_info, pool_vault_b_info, token_program_info, system_program_info] =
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

    let pool = pool_info
        .is_writable()?
        .as_account_mut::<Pool>(&clmm_api::ID)?;

    let mut amount_remaining = input_amount;
    let mut amount_calculated = 0;
    let mut curr_price = pool.sqrt_price;
    let mut curr_tick_index = pool.tick_current_index;
    let mut curr_liquidity = pool.liquidity;
    let mut curr_fee_growth_global_input = if a_to_b {
        pool.fee_growth_global_a
    } else {
        pool.fee_growth_global_b
    };
    let mut protocol_fee_sum = 0;

    while amount_remaining != 0 {
        let (next_init_tick_index, next_init_tick) =
            get_next_initialized_tick(&pool, curr_tick_index, a_to_b)?;
        let next_init_tick_price = sqrt_price_from_tick_index(next_init_tick_index)?;

        loop {
            let compute_swap_result = compute_swap(
                amount_remaining,
                pool.fee_rate,
                pool.protocol_fee_rate,
                curr_liquidity,
                curr_price,
                next_init_tick_price,
                a_to_b,
            )?;
            
            // Total amount consumed = amount_in + fee_amount + protocol_fee_amount
            // This should equal amount_fixed_delta, but we use the sum to avoid rounding errors
            let total_amount_consumed = compute_swap_result.amount_in
                .saturating_add(compute_swap_result.fee_amount)
                .saturating_add(compute_swap_result.protocol_fee_amount);
            
            // Safety check: ensure we don't consume more than available
            let amount_to_consume = total_amount_consumed.min(amount_remaining);
            
            // Safety check: ensure we make progress
            // If amount_to_consume is 0, it means we can't make progress, so break
            if amount_to_consume == 0 {
                break;
            }
            
            amount_remaining -= amount_to_consume;
            amount_calculated += compute_swap_result.amount_out;
            protocol_fee_sum += compute_swap_result.protocol_fee_amount;

            curr_fee_growth_global_input = calculate_next_fee_growth_global_input(
                compute_swap_result.fee_amount,
                curr_fee_growth_global_input,
                curr_liquidity,
            );

            if compute_swap_result.is_max_swap {
                let (fee_growth_global_a, fee_growth_global_b) = if a_to_b {
                    (curr_fee_growth_global_input, pool.fee_growth_global_b)
                } else {
                    (pool.fee_growth_global_a, curr_fee_growth_global_input)
                };
                pool.set_tick(
                    next_init_tick_index,
                    Tick {
                        initialized: next_init_tick.initialized,
                        liquidity_net: next_init_tick.liquidity_net,
                        liquidity_gross: next_init_tick.liquidity_gross,
                        fee_growth_outside_a: fee_growth_global_a
                            - next_init_tick.fee_growth_outside_a,
                        fee_growth_outside_b: fee_growth_global_b
                            - next_init_tick.fee_growth_outside_b,
                    },
                );
                curr_liquidity =
                    get_next_liquidity(next_init_tick.liquidity_net, curr_liquidity, a_to_b);

                curr_tick_index = next_init_tick_index;
            } else {
                curr_tick_index = tick_index_from_sqrt_price(compute_swap_result.next_price);
            }

            curr_price = compute_swap_result.next_price;

            // do outer loop
            if amount_remaining == 0 || compute_swap_result.is_max_swap {
                break;
            }
        }
    }

    pool.liquidity = curr_liquidity;
    pool.sqrt_price = curr_price;
    pool.tick_current_index = curr_tick_index;
    if a_to_b {
        pool.fee_growth_global_a = curr_fee_growth_global_input;
        pool.protocol_fee_owed_a += protocol_fee_sum;
    } else {
        pool.fee_growth_global_b = curr_fee_growth_global_input;
        pool.protocol_fee_owed_b += protocol_fee_sum;
    }

    if min_output_amount > amount_calculated {
        return Err(ClmmError::InsufficientOutputAmount.into());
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

    if a_to_b {
        transfer(
            signer_info,
            signer_vault_a_info,
            pool_vault_a_info,
            token_program_info,
            input_amount,
        )?;
        transfer_signed(
            pool_info,
            pool_vault_b_info,
            signer_vault_b_info,
            token_program_info,
            amount_calculated,
            &[POOL, pool.token_mint_a.as_ref(), pool.token_mint_b.as_ref()],
        )?;
    } else {
        transfer(
            signer_info,
            signer_vault_b_info,
            pool_vault_b_info,
            token_program_info,
            input_amount,
        )?;
        transfer_signed(
            pool_info,
            pool_vault_a_info,
            signer_vault_a_info,
            token_program_info,
            amount_calculated,
            &[POOL, pool.token_mint_a.as_ref(), pool.token_mint_b.as_ref()],
        )?;
    }

    Ok(())
}

fn get_next_liquidity(liquidity_net: i64, curr_liquidity: u64, a_to_b: bool) -> u64 {
    let liquidity_net = if a_to_b {
        -liquidity_net
    } else {
        liquidity_net
    };
    ((curr_liquidity as i64) + liquidity_net) as u64
}

fn get_next_initialized_tick(
    pool: &Pool,
    curr_tick_index: i64,
    a_to_b: bool,
) -> Result<(i64, Tick), ClmmError> {
    let mut curr_offset = pool.index_to_offset(curr_tick_index);

    // For a_to_b searches, the search moves to the left. The next possible init-tick can be the 1st tick in the current offset
    // For b_to_a searches, the search moves to the right. The next possible init-tick cannot be within the current offset
    if !a_to_b {
        curr_offset += 1;
    }

    while (0..MAX_TICKS).contains(&curr_offset) {
        let tick = pool.ticks[curr_offset as usize];
        if tick.initialized == 1 {
            let next_tick_index = LOWEST_TICK_INDEX + curr_offset as i64;
            return Ok((next_tick_index, tick));
        }

        curr_offset = if a_to_b {
            curr_offset - 1
        } else {
            curr_offset + 1
        };
    }

    Err(ClmmError::NoNextInitializedTick)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct ComputeSwapResult {
    pub amount_in: u64,
    pub amount_out: u64,
    pub next_price: u64,
    pub fee_amount: u64,
    pub protocol_fee_amount: u64,
    pub is_max_swap: bool,
}

fn compute_swap(
    amount_remaining: u64,
    fee_rate: u64,
    protocol_fee_rate: u64,
    liquidity: u64,
    price_current: u64,
    price_target: u64,
    a_to_b: bool,
) -> Result<ComputeSwapResult, ClmmError> {
    // Early return if no amount remaining
    if amount_remaining == 0 {
        return Err(ClmmError::SwapAmountTooSmall.into());
    }

    // Calculate total fee rate
    let fee_total_rate = fee_rate.saturating_add(protocol_fee_rate);
    if fee_total_rate >= 10000 {
        return Err(ClmmError::SwapAmountTooSmall.into());
    }

    // amount_remaining represents the total amount available BEFORE fees
    // (user sends input_amount, fees are deducted from the swapped amount)
    // So we use amount_remaining directly - no scaling needed
    let raw_amount_available = amount_remaining;

    let initial_amount_fixed_delta =
        get_amount_fixed_delta(price_current, price_target, liquidity, a_to_b)?;
    
    let next_price = if initial_amount_fixed_delta <= raw_amount_available {
        price_target
    } else {
        get_next_price(liquidity, price_current, raw_amount_available, a_to_b)?
    };
    let is_max_swap = next_price == price_target;

    let amount_fixed_delta = if is_max_swap {
        initial_amount_fixed_delta
    } else {
        get_amount_fixed_delta(price_current, next_price, liquidity, a_to_b)?
    };
    
    // Ensure we don't exceed raw_amount_available
    let amount_fixed_delta = amount_fixed_delta.min(raw_amount_available);
    
    let amount_unfixed_delta =
        get_amount_unfixed_delta(price_current, next_price, liquidity, a_to_b)?;

    // Calculate fees using the amount_fixed_delta
    let fee_amount = amount_fixed_delta
        .checked_mul(fee_rate)
        .and_then(|v| v.checked_div(10000))
        .unwrap_or(0);
    let protocol_fee_amount = amount_fixed_delta
        .checked_mul(protocol_fee_rate)
        .and_then(|v| v.checked_div(10000))
        .unwrap_or(0);
    
    // amount_in is what actually goes into the pool (after fees)
    let amount_in = amount_fixed_delta
        .saturating_sub(fee_amount)
        .saturating_sub(protocol_fee_amount);

    Ok(ComputeSwapResult {
        amount_in,
        amount_out: amount_unfixed_delta,
        next_price,
        fee_amount,
        protocol_fee_amount,
        is_max_swap,
    })
}

fn get_amount_fixed_delta(
    sqrt_price_current: u64,
    sqrt_price_target: u64,
    liquidity: u64,
    a_to_b: bool,
) -> Result<u64, ClmmError> {
    if a_to_b {
        get_delta_a(liquidity, sqrt_price_current, sqrt_price_target, true)
    } else {
        get_delta_b(liquidity, sqrt_price_current, sqrt_price_target, true)
    }
}

fn get_amount_unfixed_delta(
    sqrt_price_current: u64,
    sqrt_price_target: u64,
    liquidity: u64,
    a_to_b: bool,
) -> Result<u64, ClmmError> {
    if a_to_b {
        get_delta_b(liquidity, sqrt_price_current, sqrt_price_target, false)
    } else {
        get_delta_a(liquidity, sqrt_price_current, sqrt_price_target, false)
    }
}

fn get_next_price(
    liquidity: u64,
    price_current: u64,
    amount_remaining: u64,
    a_to_b: bool,
) -> Result<u64, ClmmError> {
    if a_to_b {
        get_next_sqrt_price_a_round_up(liquidity, price_current, amount_remaining)
    } else {
        get_next_sqrt_price_b_round_down(liquidity, price_current, amount_remaining)
    }
}

fn calculate_next_fee_growth_global_input(
    fee_amount: u64,
    curr_fee_growth_global_input: u64,
    liquidity: u64,
) -> u64 {
    if liquidity == 0 {
        return curr_fee_growth_global_input;
    }
    let result = curr_fee_growth_global_input as f64 + (fee_amount as f64 * Q64 / liquidity as f64);
    result as u64
}
