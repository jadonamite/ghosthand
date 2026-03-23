# GHOSTHAND Contract Reference

## ManifestVault
**Responsibility**: Source of truth for agent policies.
* `init(owner: Address)`: Sets the administrative controller.
* `update_manifest(new_manifest: Manifest)`: Replaces the current policy. Requires owner signature.
* `get_manifest() -> Manifest`: Public getter for other contracts to read limits.

## PolicyGuard
**Responsibility**: Intercepts and validates every Soroban transaction.
* `validate_transaction(agent: Address, contract: Address, amount: i128) -> bool`: The entry point for validation logic. It performs cross-contract calls to verify the state of the Manifest and the SpendLimiter.

## SpendLimiter
**Responsibility**: Tracks rolling temporal spend.
* `check_and_update(amount: i128)`: Checks if the current amount fits in the 24h window. If it does, it updates the ledger and returns success.
* `reset_limits()`: Owner-only function to manually clear the rolling window.

## EmergencyBrake
**Responsibility**: Immediate account lockdown.
* `halt()`: Can be called by emergency contacts. Sets the account flags to freeze the agent.
* `resume()`: Can only be called by the owner to restore autonomy.
