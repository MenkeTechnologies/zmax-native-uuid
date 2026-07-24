```
██╗   ██╗██╗   ██╗██╗██████╗
██║   ██║██║   ██║██║██╔══██╗
██║   ██║██║   ██║██║██║  ██║
██║   ██║██║   ██║██║██║  ██║
╚██████╔╝╚██████╔╝██║██████╔╝
 ╚═════╝  ╚═════╝ ╚═╝╚═════╝
```

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![zmax plugin](https://img.shields.io/badge/zmax-native%20plugin-blue.svg)](https://github.com/MenkeTechnologies/zmax)

### `[RANDOM UUIDv4 AT THE CURSOR — COMPILED]`

> *"uuid — one word, and a fresh v4 is in the buffer."*

## `[NATIVE ZMAX PLUGIN]`

`:uuid` inserts a random RFC 4122 **version-4 UUID** at the cursor — as a **native [zmax](https://github.com/MenkeTechnologies/zmax) plugin**: a compiled Rust `cdylib` loaded at runtime over zmax's stable C ABI, no editor recompile. Entropy is read from `/dev/urandom`, so the crate has **zero dependencies**.

### [`zmax`](https://github.com/MenkeTechnologies/zmax) &middot; [`zmax-native`](https://github.com/MenkeTechnologies/zmax/tree/main/zmax-native) &middot; [`docs`](https://github.com/MenkeTechnologies/zmax/blob/main/docs/PACKAGES.md)

---

## Table of Contents

- [\[0x00\] Overview](#0x00-overview)
- [\[0x01\] Install](#0x01-install)
- [\[0x02\] Usage](#0x02-usage)
- [\[0x03\] How it works](#0x03-how-it-works)
- [\[0xFF\] License](#0xff-license)

---

## [0x00] OVERVIEW

```text
:uuid          → 3f2504e0-4f89-41d3-9a0c-0305e82c3301
:uuid-upper    → 3F2504E0-4F89-41D3-9A0C-0305E82C3301
```

---

## [0x01] INSTALL

```
:zmax-native add MenkeTechnologies/zmax-native-uuid
```

[`zmax-native`](https://github.com/MenkeTechnologies/zmax/blob/main/docs/PACKAGES.md), zmax's package manager, clones the repo, runs `cargo build --release`, installs the `cdylib` into the content-addressed store under `~/.zmax/pkg/` (SHA-256 pinned), and `dlopen`s it — by **mmap**, so the loader pages the library in. To self-install on first launch and load zero-network after, add one line to `~/.zmax/init.vim` (the leading `:` is required):

```vim
:zmax-native get MenkeTechnologies/zmax-native-uuid
```

### Manual build

```sh
cargo build --release
```

Then, in zmax:

```
:zmax-native load ./target/release/libzmax_native_uuid.dylib   # .so on Linux
```

---

## [0x02] USAGE

`:uuid` inserts a lowercase UUIDv4 at the primary cursor; `:uuid-upper` inserts an uppercase one. The insertion is a single undo step.

---

## [0x03] HOW IT WORKS

The plugin registers two typable commands through the `zmax-native` SDK. Each reads 16 bytes from `/dev/urandom`, sets the version nibble to `4` and the variant bits to `10`, formats the canonical `8-4-4-4-12` hex string, and inserts it with the host `insert_text` callback (undoable as one transaction). No dependencies.

---

## [0xFF] LICENSE

MIT. Built against the [`zmax-native`](https://github.com/MenkeTechnologies/zmax/tree/main/zmax-native) plugin SDK. See [LICENSE](LICENSE).
