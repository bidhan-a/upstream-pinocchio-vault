#![cfg_attr(target_arch = "bpf", no_std)]

use pinocchio::{
    AccountView, Address, ProgramResult, error::ProgramError, no_allocator, nostd_panic_handler,
    program_entrypoint,
};
use solana_address::declare_id;

declare_id!("22222222222222222222222222222222222222222222");

nostd_panic_handler!();
no_allocator!();

program_entrypoint!(process_instruction);

pub mod instructions;
pub use instructions::*;

fn process_instruction(
    _program_id: &Address,
    accounts: &mut [AccountView],
    instruction_data: &[u8],
) -> ProgramResult {
    match instruction_data.split_first() {
        Some((Deposit::DISCRIMINATOR, data)) => Deposit::try_from((data, accounts))?.process(),
        Some((Withdraw::DISCRIMINATOR, _)) => Withdraw::try_from(accounts)?.process(),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}

#[cfg(test)]
mod tests {

    use mollusk_svm::{Mollusk, program, result::Check};
    use solana_account::Account;
    use solana_address::Address;
    use solana_instruction::{AccountMeta, Instruction};

    const DEPOSIT_AMOUNT: u64 = 1000000000;

    #[test]
    pub fn test_deposit() {
        let mollusk = Mollusk::new(
            &crate::ID,
            "target/bpfel-unknown-none/release-with-debug/libupstream_pinocchio_vault",
        );
        let program_id = crate::ID;
        let (system_program, system_account) = program::keyed_account_for_system_program();
        let owner = Address::new_unique();

        // Create the vault PDA.
        let (vault_pda, _bump) =
            Address::find_program_address(&[b"vault", &owner.as_ref()], &program_id);

        // Prepare accounts.
        let owner_account = Account::new(7000000000, 0, &system_program);
        let vault_account = Account::new(0, 0, &system_program);
        let instruction_accounts = vec![
            AccountMeta::new(owner, true),
            AccountMeta::new(vault_pda, false),
            AccountMeta::new_readonly(system_program, false),
        ];

        // Prepare instruction data.
        let mut ser_instruction_data = vec![0]; // discriminator for deposit = 0
        ser_instruction_data.extend_from_slice(&u64::to_le_bytes(DEPOSIT_AMOUNT));

        // Create instruction.
        let instruction =
            Instruction::new_with_bytes(program_id, &ser_instruction_data, instruction_accounts);

        // Create tx_accounts.
        let tx_accounts = &vec![
            (owner, owner_account.clone()),
            (vault_pda, vault_account.clone()),
            (system_program, system_account.clone()),
        ];

        // Run test.
        mollusk.process_and_validate_instruction(&instruction, tx_accounts, &[Check::success()]);
    }

    #[test]
    pub fn test_withdraw() {
        let mollusk = Mollusk::new(
            &crate::ID,
            "target/bpfel-unknown-none/release-with-debug/libupstream_pinocchio_vault",
        );
        let program_id = crate::ID;
        let (system_program, system_account) = program::keyed_account_for_system_program();
        let owner = Address::new_unique();

        // Create the vault PDA.
        let (vault_pda, _bump) =
            Address::find_program_address(&[b"vault", &owner.as_ref()], &program_id);

        // Prepare accounts.
        let owner_account = Account::new(1000000000, 0, &system_program);
        let vault_account = Account::new(DEPOSIT_AMOUNT, 0, &system_program);
        let instruction_accounts = vec![
            AccountMeta::new(owner, true),
            AccountMeta::new(vault_pda, false),
            AccountMeta::new_readonly(system_program, false),
        ];

        // Prepare instruction data.
        let ser_instruction_data = vec![1]; // discriminator for withdraw = 1

        // Create instruction.
        let instruction =
            Instruction::new_with_bytes(program_id, &ser_instruction_data, instruction_accounts);

        // Create tx_accounts.
        let tx_accounts = &vec![
            (owner, owner_account.clone()),
            (vault_pda, vault_account.clone()),
            (system_program, system_account.clone()),
        ];

        // Run test.
        mollusk.process_and_validate_instruction(&instruction, tx_accounts, &[Check::success()]);
    }
}
