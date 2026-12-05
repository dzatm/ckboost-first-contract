# CKBoost Quest Proof — "Write Your First Smart Contract 164"

Quest rewards: 1000 points · 0.1 RUSD · 0.001 BTCP · 1000 CKB · 120 mins · Difficulty 2

---

## Subtask 1 — Create Contract Project

**Proof: GitHub repository link**

https://github.com/dzatm/ckboost-first-contract

**Note:** A new Rust project for a CKB smart contract, initialized with
Cargo and structured following CKB script patterns (`.cargo/config.toml`
pins the `riscv64imac-unknown-none-elf` target; dependencies are
`ckb-std` 1.1.0 and `ckb-hash` 1.1.1). The contract compiles
successfully with `cargo build --release` to a RISC-V ELF binary for
the CKB-VM. Build instructions and honest build-status notes are in the
repo README.

---

## Subtask 2 — Implement Contract Logic

**Proof: code snippet of the main function** (from `src/main.rs` in the
repo above — paste-ready):

```rust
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
```

**Note:** The main function implements a hash-lock following CKB
patterns: it loads the running script with `load_script()`, parses the
32-byte hash from script args, loads the preimage from the witness
`lock` field with `load_witness_args(0, Source::GroupInput)`, hashes it
with CKB's blake2b (`ckb_hash::blake2b_256`), and returns exit code 0
only when the digest matches args — otherwise a specific error code
(1 = bad args, 2 = missing preimage, 3 = mismatch, 4 = syscall
failure). Entry point and allocator are registered with
`ckb_std::entry!` / `ckb_std::default_alloc!` at the top of
`src/main.rs`.
