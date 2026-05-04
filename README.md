# Pinocchio Vault

A Solana vault program built in Pinocchio using upstream BPF.

## Prerequisites

```bash
# Install sbpf-linker
cargo install sbpf-linker
```

## Building

Build your BPF program:

```bash
cargo +nightly build-bpf
```

The compiled program will be at:
```
target/bpfel-unknown-none/release/libupstream_pinocchio_vault.so
```

## Testing

Run tests:

```bash
cargo test
```

## License

MIT