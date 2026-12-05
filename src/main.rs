//! Hash-Lock — a minimal first CKB smart contract (lock script).
//!
//! The script guards a cell with a hash preimage puzzle:
//!
//! * **Script args** hold a 32-byte blake2b hash (CKB personalization
//!   `ckb-default-hash`) of a secret preimage.
//! * To spend the cell, the spender puts the preimage into the `lock`
//!   field of the witness for the first input in the script group.
//! * The script hashes the witness preimage and succeeds (exit code 0)
//!   only when the digest equals the hash stored in args.
//!
//! Anyone who knows the preimage can unlock the cell — no signature
//! needed. This is the classic "hello world" of CKB script writing and
//! exercises the core script patterns: loading the running script,
//! parsing args, loading witnesses, hashing, and returning error codes.

#![no_std]
#![no_main]

use ckb_hash::blake2b_256;
use ckb_std::{
    ckb_constants::Source,
    debug,
    default_alloc,
    entry,
    high_level::{load_script, load_witness_args},
};

// Register the entry point and the default (buddy) global allocator
// required by the CKB-VM `no_std` environment.
entry!(program_entry);
default_alloc!();

// Script-specific error codes (0 means success on CKB).
const ERROR_INVALID_ARGS: i8 = 1;
const ERROR_MISSING_PREIMAGE: i8 = 2;
const ERROR_PREIMAGE_MISMATCH: i8 = 3;
const ERROR_SYSCALL: i8 = 4;

/// Main contract logic.
///
/// Returns 0 when the witness preimage hashes to the value in args,
/// otherwise a non-zero error code that aborts the transaction.
fn program_entry() -> i8 {
    // 1. Load the running script and parse its args.
    //    Args must be exactly the 32-byte blake2b hash of the preimage.
    let script = match load_script() {
        Ok(script) => script,
        Err(_err) => {
            debug!("load_script failed: {:?}", _err);
            return ERROR_SYSCALL;
        }
    };
    let args = script.args().raw_data();
    if args.len() != 32 {
        debug!("invalid args length: {}, expected 32", args.len());
        return ERROR_INVALID_ARGS;
    }

    // 2. Load the preimage from the `lock` field of the witness attached
    //    to the first input in this script group.
    let witness_args = match load_witness_args(0, Source::GroupInput) {
        Ok(witness_args) => witness_args,
        Err(_err) => {
            debug!("load_witness_args failed: {:?}", _err);
            return ERROR_SYSCALL;
        }
    };
    let preimage = match witness_args.lock().to_opt() {
        Some(bytes) => bytes.raw_data(),
        None => {
            debug!("missing preimage in witness lock field");
            return ERROR_MISSING_PREIMAGE;
        }
    };

    // 3. Hash the preimage with CKB's blake2b (personalization
    //    "ckb-default-hash"), then compare against args.
    let digest = blake2b_256(&preimage[..]);

    if digest.as_slice() == &args[..] {
        debug!("preimage matches args hash, unlocking cell");
        0
    } else {
        debug!("preimage does not match args hash");
        ERROR_PREIMAGE_MISMATCH
    }
}
