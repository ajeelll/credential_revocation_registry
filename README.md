# Credential Revocation Registry (Arbitrum Stylus)

Minimal, low-gas onchain revocation primitive for university credentials.

Universities issue credential hashes offchain and only write revocations onchain. Employers and recruiters verify status in real time by querying one cheap read function: `is_revoked(bytes32)`.

## Story

- **Universities** issue and sign credentials offchain.
- **Onchain registry** stores revocation state only (not full credential data).
- **Employers** verify in seconds with one RPC call.
- **Result** is lower gas, privacy-preserving issuance, and globally auditable revocation state.

## Contract Surface

- `approveInstitution(address institution, bool status)` - admin only.
- `revokeCredential(bytes32 credentialHash)` - admin or approved institution.
- `isRevoked(bytes32 credentialHash)` - public read.
- Storage:
  - `mapping(bytes32 => uint40) revoked_at`
  - `mapping(address => bool) approved`

## Security + Access Control

- Admin is set once via `initialize()`.
- Only admin can approve/unapprove institutions.
- Only admin or approved institutions can revoke.
- Rejects zero institution address and zero credential hash.
- Revocation is immutable per hash (`AlreadyRevoked` on re-entry).
- Timestamp bounds checked to ensure `uint40` safety.

## Test Coverage

Unit tests in `packages/contract/src/lib.rs` validate:

- admin-only approval updates
- unauthorized approval rejection
- zero-address and zero-hash validation
- approved institution revocation
- admin revocation without explicit approval
- unauthorized revocation rejection
- duplicate-revocation rejection
- uint40 timestamp overflow rejection

## ARBuilder MCP Workflow Used

Generated and validated against ARBuilder MCP workflows:

- `orchestrate_dapp` (contract scaffold pattern)
- `get_workflow` (`deploy`, `test`)
- `ask_stylus` (minimal storage + authorization best practices)

## Build + Deploy

### Prereqs

```bash
rustup target add wasm32-unknown-unknown
cargo install --force cargo-stylus
```

### 1) Build + Check

```bash
cd packages/contract
cargo build --release --target wasm32-unknown-unknown
cargo stylus check
```

### 2) Deploy to Arbitrum Sepolia (recommended first)

```bash
cd packages/contract
echo 'YOUR_PRIVATE_KEY' > key.txt && chmod 600 key.txt
cargo stylus deploy --estimate-gas --private-key-path ./key.txt --endpoint https://sepolia-rollup.arbitrum.io/rpc
cargo stylus deploy --private-key-path ./key.txt --endpoint https://sepolia-rollup.arbitrum.io/rpc
```

Record the deployed address in `packages/contract/deployments.json` under `arbitrumSepolia.address`.

### 3) Deploy to Arbitrum Mainnet

```bash
cd packages/contract
echo 'YOUR_PRIVATE_KEY' > key.txt && chmod 600 key.txt
cargo stylus deploy --estimate-gas --private-key-path ./key.txt --endpoint https://arb1.arbitrum.io/rpc
cargo stylus deploy --private-key-path ./key.txt --endpoint https://arb1.arbitrum.io/rpc
```

Record the deployed address in `packages/contract/deployments.json` under `arbitrumOne.address`.

### 4) Initialize admin once

```bash
cast send <CONTRACT_ADDRESS> "initialize()" --private-key <PRIVATE_KEY> --rpc-url <RPC_URL>
```

## How to Interact

### 1. One-time setup: Initialize contract admin

```bash
cast send <CONTRACT_ADDRESS> "initialize()" --private-key <PRIVATE_KEY> --rpc-url <RPC_URL>
```

### 2. Approve an institution (Admin only)

```bash
cast send <CONTRACT_ADDRESS> "approveInstitution(address,bool)" <INSTITUTION_ADDRESS> true --private-key <ADMIN_KEY> --rpc-url <RPC_URL>
```

### 3. Revoke a credential hash (Authorized user)

```bash
cast send <CONTRACT_ADDRESS> "revokeCredential(bytes32)" <0x...32bytehash> --private-key <AUTHORIZED_KEY> --rpc-url <RPC_URL>
```

### 4. Public verification (anyone)

```bash
cast call <CONTRACT_ADDRESS> "isRevoked(bytes32)(bool)" <0x...32bytehash> --rpc-url <RPC_URL>
```


## Concise Product Narrative (Recruiters / Investors)

Credential Revocation Registry is an institutional trust layer for digital credentials on Arbitrum. Universities publish credentials offchain, then anchor only revocation status onchain, giving employers instant and tamper-resistant verification without exposing student data. This design minimizes gas and compliance surface while enabling real-time global credential checks through a simple API and wallet-compatible infrastructure.


### Deployed Addresses

- **Arbitrum Sepolia:** `0x6e7ef6996b69f2dc4076bdc0c23ba76b28fe3834`
- **Arbitrum One:** `0x5c31858bd9769cfc29dc36f0cb40bc90cdff321a`

### Development Tools

Built using [ARBuilder](https://github.com/Quantum3-Labs/ARBuilder) and Claude Sonnet 4.6.


## License

MIT

