//! Fast tests that call the program like a normal Rust function.

use solana_counter::{process_instruction, state::Counter};
use solana_program::{
    account_info::AccountInfo, entrypoint::ProgramResult, program_error::ProgramError,
    pubkey::Pubkey,
};

/// A pretend blockchain holding one counter account.
struct World {
    program_id: Pubkey,
    account_owner: Pubkey,
    data: Vec<u8>,
}

impl World {
    fn new() -> Self {
        let program_id = Pubkey::new_unique();
        Self {
            program_id,
            account_owner: program_id,
            data: vec![0; Counter::SIZE],
        }
    }

    fn send(&mut self, user: &Pubkey, signed: bool, instruction: &[u8]) -> ProgramResult {
        self.send_with(user, signed, true, instruction)
    }

    fn send_with(
        &mut self,
        user: &Pubkey,
        signed: bool,
        counter_signed: bool,
        instruction: &[u8],
    ) -> ProgramResult {
        let counter_key = Pubkey::new_unique();
        let system = Pubkey::default();
        let (mut lamports_a, mut lamports_b) = (1, 1);
        let accounts = [
            AccountInfo::new(
                &counter_key,
                counter_signed,
                true,
                &mut lamports_a,
                &mut self.data,
                &self.account_owner,
                false,
            ),
            AccountInfo::new(
                user,
                signed,
                false,
                &mut lamports_b,
                &mut [],
                &system,
                false,
            ),
        ];
        process_instruction(&self.program_id, &accounts, instruction)
    }

    fn count(&self) -> u64 {
        Counter::load(&self.data).unwrap().count
    }
}

#[test]
fn says_hello() {
    assert_eq!(process_instruction(&Pubkey::new_unique(), &[], &[]), Ok(()));
}

#[test]
fn owner_can_count_up_and_down() {
    let (mut world, alice) = (World::new(), Pubkey::new_unique());
    world.send(&alice, true, &[0]).unwrap();
    world.send(&alice, true, &[1]).unwrap();
    world.send(&alice, true, &[1]).unwrap();
    assert_eq!(world.count(), 2);
    world.send(&alice, true, &[2]).unwrap();
    assert_eq!(world.count(), 1);
}

#[test]
fn stranger_is_rejected() {
    let (mut world, alice) = (World::new(), Pubkey::new_unique());
    world.send(&alice, true, &[0]).unwrap();
    let result = world.send(&Pubkey::new_unique(), true, &[1]);
    assert_eq!(result, Err(ProgramError::IncorrectAuthority));
    assert_eq!(world.count(), 0);
}

#[test]
fn owner_must_sign() {
    let (mut world, alice) = (World::new(), Pubkey::new_unique());
    world.send(&alice, true, &[0]).unwrap();
    let result = world.send(&alice, false, &[1]);
    assert_eq!(result, Err(ProgramError::MissingRequiredSignature));
}

#[test]
fn new_counter_account_must_sign() {
    let (mut world, alice) = (World::new(), Pubkey::new_unique());
    let result = world.send_with(&alice, true, false, &[0]);
    assert_eq!(result, Err(ProgramError::MissingRequiredSignature));
}

#[test]
fn cannot_be_created_twice() {
    let (mut world, alice) = (World::new(), Pubkey::new_unique());
    world.send(&alice, true, &[0]).unwrap();
    let result = world.send(&alice, true, &[0]);
    assert_eq!(result, Err(ProgramError::AccountAlreadyInitialized));
}

#[test]
fn must_be_created_first() {
    let result = World::new().send(&Pubkey::new_unique(), true, &[1]);
    assert_eq!(result, Err(ProgramError::UninitializedAccount));
}

#[test]
fn count_never_wraps_around() {
    let (mut world, alice) = (World::new(), Pubkey::new_unique());
    world.send(&alice, true, &[0]).unwrap();
    let below_zero = world.send(&alice, true, &[2]);
    assert_eq!(below_zero, Err(ProgramError::ArithmeticOverflow));

    let full = Counter {
        owner: alice,
        count: u64::MAX,
    };
    full.save(&mut world.data).unwrap();
    let too_big = world.send(&alice, true, &[1]);
    assert_eq!(too_big, Err(ProgramError::ArithmeticOverflow));
    assert_eq!(world.count(), u64::MAX);
}

#[test]
fn rejects_accounts_from_other_programs() {
    let mut world = World::new();
    world.account_owner = Pubkey::new_unique();
    let result = world.send(&Pubkey::new_unique(), true, &[0]);
    assert_eq!(result, Err(ProgramError::IncorrectProgramId));
}

#[test]
fn rejects_unknown_instructions() {
    for bad in [&[9][..], &[1, 1][..]] {
        let result = World::new().send(&Pubkey::new_unique(), true, bad);
        assert_eq!(result, Err(ProgramError::InvalidInstructionData));
    }
}
