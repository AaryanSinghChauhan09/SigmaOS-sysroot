# SigmaOS-sysroot

Assembles the directory tree that becomes the bootable system: ```text <sysroot>/ boot/vmlinuz-<triple> kernel image boot/initramfs-<triple>.img initramfs archive usr/bin/… userland binaries (coreutils…) usr/lib/… libraries etc/… configuration ```

## Overview

`SigmaOS-sysroot` — Assembles the directory tree that becomes the bootable system: ```text <sysroot>/ boot/vmlinuz-<triple> kernel image boot/initramfs-<triple>.img initramfs archive usr/bin/… userland binaries (coreutils…) usr/lib/… libraries etc/… configuration ```. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
