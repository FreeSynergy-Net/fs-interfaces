# fs-vault contract: a secret by reference – DRAFT 0.1 (2026-11-30, TS-0 of the vault plan)
#
# STATUS: DRAFT, PROVISIONAL. Owner program: fs-vault (not built yet). Lives in fs-interfaces (ADR 0045). Consumers so far: none.
# Plan: .scratch/vault-plan/SCHNITT.md (2a, 2b, 2c). Interface first: the contract is here, the service comes after.
#
# Pattern: Proxy – a module keeps only a `SecretId`; the value is handed out by the vault alone, and only to the permitted
# runner at the moment of use (`lease`).
#
# Rules of this file:
# * A secret is a value plus metadata. The metadata (`EntryMeta`) is an AS2 object and can be read, listed and logged; the
#   value never is part of it. No field of `EntryMeta` carries a value, and none ever will.
# * The value travels in exactly three places, each a `Data` field marked `$Cli.secret`: `SecretInput.submit` (from the secret
#   field of a form to the vault), `Lease.material` (from the vault to the permitted runner) and `Vault.showOnce` (from the
#   vault to the secret display of the forms, once, for a person). Nowhere else: not in `FormSource`, `invoke`, `changes`,
#   a history row, a log line, an error text, an export.
# * No method of this file is ever an MCP tool: the switch of the vault is the type `Never` (ADR 0054, addendum 2 (c)), the
#   marks in `fs-mcp/marks/vault.toml` say `excluded`, and the test "the vault gives nothing out" pins both.
# * "Only a person" for `showOnce` is a promise of this contract only: it is enforced by fs-module-vault (TS-2) and fs-forms (TS-3), not by this file.
# * Only a person writes (ADR 0054): the vault checks the peer identity (trusted path) before every method.
# * `forget` is logical at once and physical after the next key run (ADR 0108 E3); the answer does not claim more.
# * `lock` is the end of the vault process: the key is dropped (zeroize), the store is closed and the service stops; the next connection starts it anew and it fetches the key again. So there is no `unlock` in this contract.
# * Order of reading an answer of `lease` (and of `showOnce`, `confirm`): the caller checks `problem` FIRST; only when it is not set is `lease` (or `value`) present. A refused `lease` has an empty `lease` field. Methods without a `problem` field refuse with an RPC error.
# * `list(owner)`: `owner` must be the IRI of the vault's own person ("me", resolved by the service). It is never chosen by the caller; any other owner is refused with the RPC error `not-owner`.
#
# Evolution rules (Cap'n Proto): never renumber or remove fields/methods; only append. The old methods with a clear-text
# secret in streaming, messenger and surveys stay as they are; the vault adds methods with a `SecretId` next to them.

@0xb5f4419e2b96c571;

using C = import "common.capnp";
using Uuid = C.Uuid;
using Timestamp = C.Timestamp;
using Cli = import "/capnpc_cli.capnp";   # the marks of the generators of tools and command lines (`$Cli.secret`)

# Pattern: Value object – the stored reference to an entry, a UUIDv7 (ADR 0027) that says nothing about the value.
# Rust: `fs_types::SecretId`.
struct SecretId { id @0 :Uuid; }

# Pattern: State – an entry moves only along fixed steps: active -> rotating -> active, active <-> disabled, any -> forgotten;
# `forgotten` is the end (the entry stays as a tombstone, its value is gone logically).
enum EntryState {
  active    @0;
  disabled  @1;                  # no lease and no showOnce until `enable`
  rotating  @2;                  # a new value was asked for; the old one is wiped after `confirm`; `cancelRotate` wipes the new one and keeps the old
  forgotten @3;
}

# The metadata of an entry: the AS2 side. Never the value, never a hash or a prefix of it.
struct EntryMeta {
  id      @0 :SecretId;
  kind    @1 :Text;              # `password`, `token`, `stream-key`, `api-key`, `s3-credentials`, `device-key`, `oauth-client`, `store-key`; an open list (ADR 0067 section 1)
  label   @2 :Text;              # what the person calls it
  owner   @3 :Text;              # IRI of the person (PersonRef.id)
  allowed @4 :List(Text);        # ids of the programs (identity of the trusted path) that may lease it
  state   @5 :EntryState;
  created @6 :Timestamp;
  rotated @7 :Timestamp;         # unixMillis 0 = never rotated
  shown   @8 :Bool;              # `showOnce` was used; it works only while this is false
}

# Pattern: Capability object – handed out by the vault to the secret field of the forms only. The value goes field -> vault
# and never through `FormSource`, `invoke` or `changes`.
interface SecretInput {
  # Stores the value. The first call returns the id; a second call on the same capability is refused (one capability, one value).
  submit @0 (value :Data $Cli.secret) -> (id :SecretId);
}

# Pattern: Capability object (with RAII) – issued by the vault for ONE use and only for the permitted peer; dropping it ends it.
interface Lease {
  # The value, for the handshake. The caller wraps it in `fs_types::Secret` at once and drops it afterwards.
  material @0 () -> (value :Data $Cli.secret);
  release  @1 () -> ();
}

# Pattern: Proxy – the one door to the values (the interface head, see the top of this file).
interface Vault {
  # --- put in
  # The person types the value into a secret field of a form: the vault returns the capability for that field.
  input    @0 (kind :Text, label :Text, allowed :List(Text)) -> (field :SecretInput);
  # The vault makes the value itself (random bytes) and nobody sees it; the entry is used by `lease`.
  generate @1 (kind :Text, label :Text, allowed :List(Text), bytes :UInt16) -> (id :SecretId);

  # --- use without reading it out
  # Checks the peer identity against `EntryMeta.allowed` and the state `active`. `problem` is set when refused (no lease then).
  # `purpose` says why the lease is asked: 1 to 3 words joined by dots (`deploy.broadcast-start`), each `[a-z][a-z0-9-]*` with at most 24
  # characters, at most 64 in all, and never a run of 16 or more hex digits. A naming contract for the caller, not a proof: a caller
  # must never put a value here (fs-vault `meta.rs`, `Purpose`).
  lease    @2 (id :SecretId, purpose :Text) -> (lease :Lease, problem :C.Problem);

  # --- show once (only the secret display of the forms, only a person, only while `shown` is false)
  showOnce @3 (id :SecretId) -> (value :Data $Cli.secret, problem :C.Problem);

  # --- rotate: same id, new value; the old one is wiped after `confirm`
  rotate   @4 (id :SecretId) -> (field :SecretInput);
  confirm  @5 (id :SecretId) -> (problem :C.Problem);

  # --- lock and unlock one entry; `lock` is the quick lock of the whole vault (ADR 0108 E10): the key leaves the memory
  disable  @6 (id :SecretId) -> ();
  enable   @7 (id :SecretId) -> ();
  lock     @8 () -> ();

  # --- forget: logically gone now, physically after the next key run (ADR 0108 E3)
  forget   @9 (id :SecretId) -> ();

  # --- read without the value
  meta     @10 (id :SecretId) -> (meta :EntryMeta);
  list     @11 (owner :Text) -> (items :List(EntryMeta));

  # --- give up a rotation (appended @12, nothing renumbered)
  # Pattern: Command (the undo of `rotate`). Rotating -> active with the OLD value kept, the pending one wiped. Without it an entry whose
  # `submit` never comes would stay in `rotating` for good. Only a person, like `rotate`.
  cancelRotate @12 (id :SecretId) -> ();
}
