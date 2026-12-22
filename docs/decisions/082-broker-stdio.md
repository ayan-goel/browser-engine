# 082 · Controlled broker descriptors

**Offline M4 · 2026-12-22 · A03, S01–S03**

[ADR 087](087-broker-stop.md) supersedes the Rust pipe thread and blocking
wait for controlled launches. [ADR 090](090-broker-lease.md)
covers cooperative signed broker Stop. Abrupt caller loss remains open.

Extend [ADR 042](042-broker-ipc.md) for the controlled broker, including
the [signed service](058-broker-service.md). The
[Rust 1.88 Unix launcher](https://github.com/rust-lang/rust/blob/1.88.0/library/std/src/sys/process/unix/unix.rs#L671-L798)
sets up standard streams and signal defaults. It leaves an unrelated
inheritable writer open on both tested systems. A stray writer can
prevent EOF, and a descriptor can carry authority across a sandbox boundary.

Use the locked libc bindings for [posix_spawn](../../crates/broker/src/ipc/launch.rs).
Keep the fixed absolute path, child mode, tab and document arguments.
Supply an empty environment, change to `/` in the child, preserve the
signal mask and reset SIGPIPE as Rust does. Duplicate the two private
pipe ends onto 0 and 1 and open `/dev/null` write-only on 2. Reject a
source that aliases a standard stream. On macOS use the public
`POSIX_SPAWN_CLOEXEC_DEFAULT` flag so only descriptors created by the
file actions survive. Use `posix_spawn_file_actions_addchdir_np` for the
macOS 14 deployment target. The Linux fixture runner requires glibc 2.34+
for `posix_spawn_file_actions_addclosefrom_np` after mapping the streams.
Refuse errors without a second launch path. Do not enumerate descriptors,
change the service's open files or run application code after fork.

This costs a small unsafe boundary and explicit [child ownership](../../crates/broker/src/ipc/launch/process.rs).
The worker alone may reap its child. Require normal child wait semantics,
no independent reaper and the existing no-descendants assumption. Keep
the five-second pipe watchdog. On cancellation or timeout, terminate and
wait before joining blocked I/O. On close, consume the same wait right at
most once. A launch failure still consumes the admitted generation.

The [marker checks](../verification/network.md#controlled-broker-descriptors)
only observe a synthetic pipe. The signed study keeps the original
[identity checks](050-launch-identity.md) and assumes an unchanged local
build between validation and spawn. This does not prove production identity,
descriptor provenance on XPC, descendant isolation, storage separation or
behavior with network privileges. [ADR 036](036-broker-authority.md) applies.
