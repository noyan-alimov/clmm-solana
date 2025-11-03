use clmm_api::prelude::*;
use solana_program::{
    account_info::AccountInfo, entrypoint::ProgramResult, program_error::ProgramError,
};
use steel::*;

pub fn process_init_position(accounts: &[AccountInfo<'_>], data: &[u8]) -> ProgramResult {
    let args = InitPosition::try_from_bytes(data)?;
    let tick_lower_index = i64::from_le_bytes(args.tick_lower_index);
    let tick_upper_index = i64::from_le_bytes(args.tick_upper_index);

    let [signer_info, position_info, pool_info, system_program_info] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    signer_info.is_signer()?;

    pool_info
        .as_account::<Pool>(&clmm_api::ID)?
        .assert(|pool| {
            pool.check_tick_index_is_within_bounds_and_adheres_to_tick_spacing(tick_lower_index)
        })?
        .assert(|pool| {
            pool.check_tick_index_is_within_bounds_and_adheres_to_tick_spacing(tick_upper_index)
        })?;

    let position = position_pda(*pool_info.key, *signer_info.key);
    if position_info.key != &position.0 {
        return Err(ClmmError::InvalidAccount.into());
    }

    if system_program_info.key != &system_program::ID {
        return Err(ClmmError::InvalidAccount.into());
    }

    create_program_account::<Position>(
        position_info,
        system_program_info,
        signer_info,
        &clmm_api::ID,
        &[POSITION, pool_info.key.as_ref(), signer_info.key.as_ref()],
    )?;

    let position = position_info.as_account_mut::<Position>(&clmm_api::ID)?;
    position.liquidity = 0;
    position.tick_lower_index = tick_lower_index;
    position.tick_upper_index = tick_upper_index;
    position.fee_growth_checkpoint_a = 0;
    position.fee_growth_checkpoint_b = 0;
    position.fee_owed_a = 0;
    position.fee_owed_b = 0;

    Ok(())
}
