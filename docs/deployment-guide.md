# GHOSTHAND Deployment Guide

Follow these steps to deploy a GHOSTHAND instance on the Stellar Testnet.

1. **Environment Preparation**: Ensure you have the Soroban-CLI installed. Configure your identity:
   `soroban config identity create owner`
   `soroban config identity create agent`

2. **Contract Compilation**: Build the entire workspace to generate WASM files.
   `cargo build --target wasm32-unknown-unknown --release`

3. **Deploy ManifestVault**: 
   `soroban contract deploy --wasm target/wasm32-unknown-unknown/release/manifest_vault.wasm --source owner --network testnet`
   Note the Contract ID.

4. **Initialize Vault**:
   `soroban contract invoke --id <VAULT_ID> --source owner --network testnet -- init --owner <OWNER_ADDR>`

5. **Deploy PolicyGuard**:
   Deploy the guard and link it to the Vault ID in the initialization phase.

6. **Account Transformation**:
   Convert the standard agent account into a Smart Account by setting its signers to the PolicyGuard contract ID. This ensures the guard must approve all signatures.

7. **Verification**:
   Attempt to send a transaction that exceeds the manifest limit. Verify that the network returns a `ContractError` with the code corresponding to `VaultError::NotAuthorized`.
