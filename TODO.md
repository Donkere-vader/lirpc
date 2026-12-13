# TODO: LiRPC (framework)

Small issues in LiRPC 0.3.0-rc4 found while migrating Coureur. None of them break Coureur today.

## Generated TypeScript types

- [x] **`Option`/`Result` values are typed as `T[]` instead of `[T]`.** The server sends exactly
      one value (`{"type":"Some","inner":[v]}`), but `lirpc_ts_codegen` types it as
      `inner: T[]`. TypeScript then can't tell that `inner[0]` is always there. Fix: emit a
      one-element tuple (`TsType::Tuple(vec![..])` instead of `TsType::Array(..)` in
      `rust_type_to_ts_type` for `Option` and `Result`).
- [x] **`None` has no `inner` in its TS type.** The server sends `{"type":"None","inner":[]}`, but
      the generated type is `{ type: "None" }`. Add `inner: []` so the type matches the wire format.

## Other observations

- [ ] **Unit enum variants send `"inner": {}` but the TS type says `inner: []`** (e.g.
      `UserLeagueRoleDto` arrives as `{"type":"Owner","inner":{}}`).
- [ ] **`lirpc_ts_client` has no public close/disconnect hook.** The `onClose` callback stays
      internal, so an app can't show a "disconnected" state or reconnect. A call made after the
      socket closes can also hang, because `WebSocket.send` on a closed socket fails silently.
- [ ] **`lirpc_ts_client` only understands error payloads shaped `{ error, detail }`.** Anything
      else becomes a generic `LiRpcSerdeError` and the original payload is lost. This includes
      `LiRpcExtractorError`, which sends `{ code, message }`.
- [ ] **The npm `lirpc_ts_client` is still at `0.3.0-rc1`**, behind the crates.
- [ ] **The generated `index.ts` is one long line**, so it has to be excluded from formatters and
      its diffs are hard to read.
