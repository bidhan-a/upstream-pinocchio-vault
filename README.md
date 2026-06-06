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

## Debug Build

Build your BPF program in debug mode:

```bash
cargo +nightly build-bpf-debug
```

The compiled program with debug info will be at:
```
target/bpfel-unknown-none/release-with-debug/libupstream_pinocchio_vault.so
```

## Testing

Run tests:

```bash
cargo test
```

## License

MIT