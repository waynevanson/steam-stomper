# Local patches to `bevy_stdb` 0.14.0

Source: <https://github.com/onx2/bevy_stdb> at commit
`0c649e638f73afd20686c52a8e7911d043c048ed` (same code as the 0.14.0 crates.io
release, MIT OR Apache-2.0).

Upstream `main` and the 0.14.0 release compile against an older
SpacetimeDB 2.x callback API. This workspace uses `spacetimedb-sdk = 2.18.0`,
whose 2.18 release changed the SDK signatures below. The local copy has three
compatibility fixes:

1. `src/connection/mod.rs`: `DbConnectionBuilder::on_disconnect` now passes
   `(ctx, error, next_reconnect)`, so the callback accepts the third argument.
2. `src/connection/mod.rs`: `DbConnectionBuilder::on_connect_error` likewise
   accepts `(ctx, error, next_reconnect)`.
3. `src/subscription.rs`: `SubscriptionBuilder::on_applied` now takes an
   `FnMut` callback. The applied key is cloned on each call instead of being
   moved out of the closure.

No behaviour changes beyond compiling against SpacetimeDB 2.18. If upstream
adds 2.18 support, this directory can be replaced with a git dependency.
