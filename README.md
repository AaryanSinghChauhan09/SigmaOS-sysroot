# SigmaOS-sysroot

Assembles the directory tree that becomes the bootable system: ```text <sysroot>/ boot/vmlinuz-<triple> kernel image boot/initramfs-<triple>.img initramfs archive usr/bin/… userland binaries (coreutils…) usr/lib/… libraries etc/… configuration ```.

- **Category:** Compilers
- **Engine:** toolchain
- **Language:** Rust

## Build & Test

```sh
cargo build
cargo test
```

Part of the SigmaOS multi-repository component ecosystem.
