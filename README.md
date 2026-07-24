# zmax-native-uuid

A native (compiled Rust) [zmax](https://github.com/MenkeTechnologies/zmax) plugin
that inserts a random UUIDv4 at the cursor.

## Install

```
:zmax-native add MenkeTechnologies/zmax-native-uuid
```

Or self-installing on first launch (zero network after), in your config:

```
:zmax-native get MenkeTechnologies/zmax-native-uuid
```

## Use

```
:uuid         inserts e.g.  3f2504e0-4f89-41d3-9a0c-0305e82c3301
:uuid-upper   inserts e.g.  3F2504E0-4F89-41D3-9A0C-0305E82C3301
```

The insertion is one undo step. Randomness is read from `/dev/urandom`, so the
crate has zero dependencies.

## Build manually

```
cargo build --release
:zmax-native load ./target/release/libzmax_native_uuid.dylib
```

Built against the [`zmax-native`](https://github.com/MenkeTechnologies/zmax/tree/main/zmax-native)
plugin SDK.
