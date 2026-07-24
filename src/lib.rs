//! `zmax-native-uuid` — a native zmax plugin that inserts a random UUIDv4 at the
//! cursor. Exercises the host `insert_text` callback. Randomness comes from
//! `/dev/urandom` so the crate keeps zero dependencies (a stable-ABI plugin
//! should stay tiny).
//!
//! ```text
//! :zmax-native add MenkeTechnologies/zmax-native-uuid
//! :uuid         → inserts e.g. 3f2504e0-4f89-41d3-9a0c-0305e82c3301
//! :uuid-upper   → same, uppercase
//! ```

use std::io::Read;
use std::os::raw::c_int;

use zmax_native::{declare_plugin, Args, Host};

/// Generate a random RFC 4122 version-4 UUID string, or `None` if the system
/// entropy source can't be read.
fn gen_uuid() -> Option<String> {
    let mut b = [0u8; 16];
    std::fs::File::open("/dev/urandom")
        .ok()?
        .read_exact(&mut b)
        .ok()?;
    // Set the version (4) and variant (RFC 4122) bits.
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    Some(format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-\
         {:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7], b[8], b[9], b[10], b[11],
        b[12], b[13], b[14], b[15]
    ))
}

/// `:uuid` — insert a lowercase UUIDv4 at the cursor.
fn uuid(host: &Host, _args: &Args) -> c_int {
    let Some(u) = gen_uuid() else {
        host.error("uuid: cannot read /dev/urandom");
        return 1;
    };
    if host.insert_text(&u) {
        0
    } else {
        host.error("uuid: no active buffer");
        1
    }
}

/// `:uuid-upper` — insert an uppercase UUIDv4 at the cursor.
fn uuid_upper(host: &Host, _args: &Args) -> c_int {
    let Some(u) = gen_uuid() else {
        host.error("uuid: cannot read /dev/urandom");
        return 1;
    };
    if host.insert_text(&u.to_uppercase()) {
        0
    } else {
        host.error("uuid: no active buffer");
        1
    }
}

declare_plugin! {
    name: "uuid",
    version: "0.1.0",
    commands: {
        "uuid" => uuid,
        "uuid-upper" => uuid_upper,
    },
}
