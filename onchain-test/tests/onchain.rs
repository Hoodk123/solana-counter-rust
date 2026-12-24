//! Runs the compiled program with real transactions and signatures.
//!
//! Build it first, from the main folder: `cargo build-sbf`

use litesvm::LiteSVM;
use solana_address::Address;
use solana_instruction::{AccountMeta, Instruction};
use solana_keypair::Keypair;
use solana_message::Message;
use solana_signer::Signer;
use solana_system_interface::instruction::create_account;
use solana_transaction::Transaction;

const PROGRAM: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../target/deploy/solana_counter.so"
);
const COUNTER_SIZE: usize = 41;

/// Returns the program's logs, or a description of the error.
fn send(
    svm: &mut LiteSVM,
    instructions: &[Instruction],
    signers: &[&Keypair],
) -> Result<Vec<String>, String> {
    let message = Message::new(instructions, Some(&signers[0].pubkey()));
    let transaction = Transaction::new(signers, message, svm.latest_blockhash());
    let result = svm.send_transaction(transaction);
    svm.expire_blockhash(); // lets us send the same instruction again
    match result {
        Ok(details) => Ok(details.logs),
        Err(failure) => Err(format!("{:?}", failure.err)),
    }
}

#[test]
fn counter_works_on_a_solana_vm() {
    let mut svm = LiteSVM::new();
    let program = Address::new_unique();
    svm.add_program_from_file(program, PROGRAM)
        .expect("run `cargo build-sbf` in the main folder first");

    let (alice, bob, counter) = (Keypair::new(), Keypair::new(), Keypair::new());
    svm.airdrop(&alice.pubkey(), 1_000_000_000).unwrap();
    svm.airdrop(&bob.pubkey(), 1_000_000_000).unwrap();

    let change = |user: &Keypair, byte: u8| Instruction {
        program_id: program,
        accounts: vec![
            AccountMeta::new(counter.pubkey(), false),
            AccountMeta::new_readonly(user.pubkey(), true),
        ],
        data: vec![byte],
    };
    let count = |svm: &LiteSVM| {
        let account = svm.get_account(&counter.pubkey()).unwrap();
        u64::from_le_bytes(account.data[33..41].try_into().unwrap())
    };

    // An empty instruction says hello.
    let hello = Instruction {
        program_id: program,
        accounts: vec![],
        data: vec![],
    };
    let logs = send(&mut svm, &[hello], &[&alice]).unwrap();
    assert!(logs.iter().any(|line| line.contains("Hello from Rust")));

    // Make the account and set up the counter in one transaction.
    let rent = svm.minimum_balance_for_rent_exemption(COUNTER_SIZE);
    let create = create_account(
        &alice.pubkey(),
        &counter.pubkey(),
        rent,
        COUNTER_SIZE as u64,
        &program,
    );
    let mut initialize = change(&alice, 0);
    initialize.accounts[0].is_signer = true;
    send(&mut svm, &[create, initialize], &[&alice, &counter]).unwrap();
    assert_eq!(count(&svm), 0);

    // Alice owns the counter, so she can change it.
    send(&mut svm, &[change(&alice, 1)], &[&alice]).unwrap();
    send(&mut svm, &[change(&alice, 1)], &[&alice]).unwrap();
    send(&mut svm, &[change(&alice, 2)], &[&alice]).unwrap();
    assert_eq!(count(&svm), 1);

    // Bob does not, so Solana rejects him and the count stays the same.
    let error = send(&mut svm, &[change(&bob, 1)], &[&bob]).unwrap_err();
    assert!(error.contains("IncorrectAuthority"), "{error}");
    assert_eq!(count(&svm), 1);
}
