# GHOSTHAND System Architecture

## Overview
GHOSTHAND is designed as a multi-layered security wrapper for AI agents on the Stellar network. The core philosophy is that "Authority is not Permission." While an AI agent may possess the cryptographic keys to an account, the Soroban smart account layer ensures that those keys can only be exercised within a strictly defined "Intent Manifest."

## ASCII Diagram

[ AI MODEL ] -> [ SIGNED INTENT ] -> [ STELLAR NETWORK ]
                                           |
                                 [ SOROBAN SMART ACCOUNT ]
                                           |
                      ┌────────────────────┴────────────────────┐
                      │         POLICY GUARD (Validator)         │
                      └────────────────────┬────────────────────┘
                                           |
            ┌───────────────┬──────────────┼──────────────┬──────────────┐
            ▼               ▼              ▼              ▼              ▼
    [ManifestVault]  [SpendLimiter]  [ContractACL]  [VetoBuffer]  [EmergencyBrake]



## Module Definitions
1. **ManifestVault**: This is the "Constitution" of the agent. It is the only module that stores persistent state regarding the agent's identity and its overarching limits. It utilizes Soroban's `persistent` storage to ensure that the policy survives ledger upgrades.

2. **PolicyGuard**: The central brain. Every transaction submitted to the GHOSTHAND account triggers the `__check_auth` hook in Soroban. This hook calls the PolicyGuard, which orchestrates checks across all other modules. It is stateless, acting only as a logic router.

3. **SpendLimiter**: A critical component for preventing "death by a thousand cuts." Even if an agent stays within single transaction limits, it could drain a wallet by sending thousands of small transactions. The SpendLimiter uses a sliding window algorithm based on ledger timestamps to enforce hourly and daily caps.

4. **ContractACL**: AI agents are prone to interacting with malicious contracts if prompted correctly (prompt injection). The ACL ensures that the agent can ONLY call functions on pre-approved contract addresses.

5. **EmergencyBrake**: In the event of a detected anomaly, either the owner or a designated emergency contact can trigger a halt. This flips the account's `AUTH_REQUIRED` flag on Stellar, requiring every future transaction to be co-signed by the owner's hardware wallet.

## Security Guarantees
The architecture guarantees that even if the AI Agent's private key is leaked on the open web, the attacker can only spend up to the daily limit on pre-approved, safe contracts until the owner triggers the brake. This transforms a total loss scenario into a manageable, capped risk.
