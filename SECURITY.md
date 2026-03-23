# Security Policy

## Disclosure Policy
Please report any vulnerabilities to `security@ghosthand.io`. We aim to respond within 24 hours. Do not open public issues for security vulnerabilities.

## Contracts In Scope
* `ManifestVault`
* `PolicyGuard`
* `SpendLimiter`
* `ContractACL`
* `VetoBuffer`
* `EmergencyBrake`

## Severity Classification
| Severity | Description |
| --- | --- |
| Critical | Direct theft of funds, bypassing the Manifest entirely. |
| High | Unauthorized modification of the Manifest by the Agent key. |
| Medium | Denial of service of the Emergency Brake. |
| Low | Event emission failures or gas optimization issues. |

## Known Design Limitations
* **Oracle Risk**: GHOSTHAND relies on the ledger timestamp for spend limits; extreme ledger congestion may delay window resets.
* **Asset Valuation**: Value-based limits are calculated using Soroban-compatible price feeds (e.g., Band/Stork).
