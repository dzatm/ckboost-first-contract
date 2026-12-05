# ckboost-first-contract

My first CKB smart contract: a **hash-lock script** written in Rust for the
CKB-VM. Built for the CKBoost quest "Write Your First Smart Contract 164".

## What it does

The script guards a cell with a hash preimage puzzle:

- **Script args** contain a 32-byte blake2b hash (CKB personalization
  `ckb-default-hash`) of a secret preimage.
- To spend the cell, the spender places the preimage in the `lock` field
  of the witness for the first input in the script group.
- The script hashes the preimage and succeeds (exit code `0`) only when
  the digest matches the hash in args. Anyone who knows the preimage can
  unlock the cell — no signature required.

Error codes:

| Code | Meaning |
| ---- | ------- |
| 0 | Success — preimage matches |
| 1 | Args are not exactly 32 bytes |
| 2 | No preimage in the witness `lock` field |
| 3 | Preimage hash does not match args |
| 4 | A CKB syscall failed (e.g. script/witness could not be loaded) |

The contract exercises the core CKB script patterns: the `entry!` /
`default_alloc!` macros from `ckb-std`, loading the running script with
`load_script()`, parsing script args, loading witnesses with
`load_witness_args()`, blake2b hashing, and returning error codes.

## Project layout

```
.
├── .cargo/config.toml   # pins the build target to riscv64imac-unknown-none-elf
├── Cargo.toml           # ckb-std + blake2b-rs, CKB-style release profile
├── src/main.rs          # the hash-lock contract (single file)
├── README.md
└── PROOF.md             # quest proof package (repo link + code snippet)
```

## Build

Prerequisites: Rust (stable) with the RISC-V target:

```bash
rustup target add riscv64imac-unknown-none-elf

cargo build --release
```

No C compiler is required: the project deliberately uses `ckb-std`
without its `libc` feature and `ckb-hash` with the pure-Rust
`ckb-contract` (blake2b-ref) backend, so nothing in the dependency tree
compiles C code.

The compiled script binary is produced at:

```
target/riscv64imac-unknown-none-elf/release/ckboost-first-contract
```

## Build status (honest notes)

- ✅ The contract **compiles successfully** to a RISC-V ELF binary for
  `riscv64imac-unknown-none-elf` with `cargo build --release`
  (rustc 1.100.1, ckb-std 1.1.0).
- ❌ The binary has **not been deployed on-chain** and has not been run
  inside a live CKB transaction. Deployment (via `ckb-cli` or a capsule
  project) and integration tests with `ckb-testtool` are the next steps.
- No Capsule/`cargo-generate` scaffolding was used; this is a plain Cargo
  project following the same structure as the official
  `ckb-script-templates`.

## References

- [CKB Script Basics](https://docs.nervos.org/docs/script/script-basics)
- [ckb-std](https://github.com/nervosnetwork/ckb-std)
- [ckb-script-templates](https://github.com/nervosnetwork/ckb-script-templates)

## License

MIT
