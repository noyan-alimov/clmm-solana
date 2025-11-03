use clmm_api::prelude::*;
use solana_program::{
    account_info::AccountInfo, entrypoint::ProgramResult, program_error::ProgramError,
};
use steel::*;

pub fn process_swap(accounts: &[AccountInfo<'_>], data: &[u8]) -> ProgramResult {
    let args = Swap::try_from_bytes(data)?;
    let input_amount = u64::from_le_bytes(args.input_amount);
    let min_output_amount = u64::from_le_bytes(args.min_output_amount);
    let a_to_b = u64::from_le_bytes(args.a_to_b);

    let [signer_info, position_info, pool_info, system_program_info] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    signer_info.is_signer()?;

    if system_program_info.key != &system_program::ID {
        return Err(ClmmError::InvalidAccount.into());
    }

    Ok(())
}

fn get_amount_fixed_delta(
    sqrt_price_current: u64,
    sqrt_price_target: u64,
    liquidity: u64,
    a_to_b: bool,
) -> Result<u64, ClmmError> {
    if a_to_b {
        get_delta_a(
            liquidity,
            sqrt_price_current,
            sqrt_price_target,
            true,
        )
    } else {
        get_delta_b(
            liquidity,
            sqrt_price_current,
            sqrt_price_target,
            true,
        )
    }
}

fn get_amount_unfixed_delta(
    sqrt_price_current: u64,
    sqrt_price_target: u64,
    liquidity: u64,
    a_to_b: bool,
) -> Result<u64, ClmmError> {
    if a_to_b {
        get_delta_b(
            liquidity,
            sqrt_price_current,
            sqrt_price_target,
            false,
        )
    } else {
        get_delta_a(
            liquidity,
            sqrt_price_current,
            sqrt_price_target,
            false,
        )
    }
}
