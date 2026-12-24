//! A counter that lives on the Solana blockchain.
//!
//! Reading order for beginners:
//! 1. `instruction.rs` - what people can ask the program to do
//! 2. `state.rs`       - what the program remembers
//! 3. this file        - the rules that connect the two

pub mod instruction;
pub mod state;

use instruction::Instruction;
use solana_program::{
    account_info::{AccountInfo, next_account_info},
    entrypoint,
    entrypoint::ProgramResult,
    msg,
    program_error::ProgramError,
    pubkey::Pubkey,
};
use state::Counter;

// Tells Solana which function to call when someone uses this program.
entrypoint!(process_instruction);

/// Solana calls this once for every instruction sent to the program.
///
/// Accounts expected (except for `Hello`, which needs none):
/// 0. the counter account, writable (it must also sign `Initialize`)
/// 1. the owner's account, which must sign
pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo<'_>],
    data: &[u8],
) -> ProgramResult {
    // `?` means: if this failed, stop here and return the error.
    let instruction = Instruction::from_bytes(data)?;

    // `match` must cover every instruction, or the code will not compile.
    match instruction {
        Instruction::Hello => {
            msg!("Hello from Rust on Solana!");
            Ok(())
        }
        Instruction::Initialize => initialize(program_id, accounts),
        Instruction::Increment => change_count(program_id, accounts, |n| n.checked_add(1)),
        Instruction::Decrement => change_count(program_id, accounts, |n| n.checked_sub(1)),
    }
}

/// Set up a new counter at zero and record who owns it.
fn initialize(program_id: &Pubkey, accounts: &[AccountInfo<'_>]) -> ProgramResult {
    let (counter_account, owner) = read_accounts(program_id, accounts)?;

    // The new account signs too, so nobody else can claim it first.
    if !counter_account.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }

    let mut data = counter_account.try_borrow_mut_data()?;
    if Counter::is_initialized(&data)? {
        return Err(ProgramError::AccountAlreadyInitialized);
    }

    Counter {
        owner: *owner.key,
        count: 0,
    }
    .save(&mut data)?;
    msg!("Counter created. Count: 0");
    Ok(())
}

/// Shared by increment and decrement. `change` returns `None` if the new
/// number would not fit, so the counter can never wrap around by accident.
fn change_count(
    program_id: &Pubkey,
    accounts: &[AccountInfo<'_>],
    change: fn(u64) -> Option<u64>,
) -> ProgramResult {
    let (counter_account, owner) = read_accounts(program_id, accounts)?;

    let mut data = counter_account.try_borrow_mut_data()?;
    let mut counter = Counter::load(&data)?;

    if counter.owner != *owner.key {
        msg!("Only the owner can change this counter");
        return Err(ProgramError::IncorrectAuthority);
    }

    counter.count = change(counter.count).ok_or(ProgramError::ArithmeticOverflow)?;
    counter.save(&mut data)?;
    msg!("Count: {}", counter.count);
    Ok(())
}

/// Safety checks that every counter instruction needs.
fn read_accounts<'a, 'b>(
    program_id: &Pubkey,
    accounts: &'a [AccountInfo<'b>],
) -> Result<(&'a AccountInfo<'b>, &'a AccountInfo<'b>), ProgramError> {
    let accounts = &mut accounts.iter();
    let counter_account = next_account_info(accounts)?;
    let owner = next_account_info(accounts)?;

    // Only trust data stored in accounts that belong to this program.
    if counter_account.owner != program_id {
        return Err(ProgramError::IncorrectProgramId);
    }
    // A signature proves the owner really approved this.
    if !owner.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }
    Ok((counter_account, owner))
}
