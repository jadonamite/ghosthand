# GHOSTHAND
### Autonomous On-Chain Agent Wallet with Intent Manifests

**Problem Statement**
AI agents interacting with blockchains today are dangerous; they hold private keys directly with no enforced constraints. One model hallucination can lead to a completely drained wallet. GHOSTHAND solves this by implementing a non-custodial contract layer on Stellar/Soroban that enforces an "Intent Manifest" — a policy envelope that the agent cannot violate, even if its private key is compromised or the model fails.

**How It Works**
1. **Manifest Definition**: The owner defines a JSON-based policy (Manifest) specifying allowed contracts, assets, and spend limits.
2. **Smart Account Deployment**: A Soroban Smart Account is deployed, replacing standard Ed25519 signing with GHOSTHAND validation logic.
3. **Intent Interception**: Every transaction signed by the AI agent is intercepted by the `PolicyGuard` contract.
4. **Validation**: The `PolicyGuard` checks the transaction against the `ManifestVault` and `SpendLimiter`.
5. **Execution**: If the action is within the policy envelope, the transaction executes; otherwise, it is hard-reverted.

**Features**
* **Autonomous Policy Enforcement**: Hardcoded limits on-chain that no AI can negotiate with.
* **Rolling Spend Limits**: Sliding window hourly and daily outflow protection.
* **Contract Whitelisting**: Restricts agent interaction to verified protocols like Blend or the Stellar DEX.
* **Emergency Brake**: Instant kill-switch for owners and emergency contacts.
* **Veto Buffer**: Optional time-delay for high-value transactions.

**Tech Stack**
| Component | Technology |
| --- | --- |
| Smart Contracts | Rust, Soroban SDK |
| Frontend | React, Next.js, Tailwind CSS |
| SDK | TypeScript, Stellar-SDK |
| Simulation | Node.js, Soroban-CLI |

**Architecture Overview**
* `ManifestVault`: Stores and versions the agent's policy constitution.
* `PolicyGuard`: The central validation engine for all incoming intents.
* `SpendLimiter`: Manages temporal outflow constraints.
* `ContractACL`: Handles address-level permissions for external protocols.
* `EmergencyBrake`: Manages account-level authorization flags.

**Contributing**
Please see `CONTRIBUTING.md` for details on how to set up the environment and claim issues from the Wave Program.
