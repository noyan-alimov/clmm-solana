mod init_pool;
mod init_position;
mod increase_liquidity;
mod swap;

use init_pool::*;
use init_position::*;
use increase_liquidity::*;
use swap::*;
        
use clmm_api::prelude::*;
use steel::*;

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    data: &[u8],
) -> ProgramResult {
    let (ix, data) = parse_instruction(&clmm_api::ID, program_id, data)?;

    match ix {
        ClmmInstruction::InitPool => process_init_pool(accounts, data)?,
        ClmmInstruction::InitPosition => process_init_position(accounts, data)?,
        ClmmInstruction::IncreaseLiquidity => process_increase_liquidity(accounts, data)?,
        ClmmInstruction::Swap => process_swap(accounts, data)?,
    }

    Ok(())
}

entrypoint!(process_instruction);
