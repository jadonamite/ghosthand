use soroban_sdk::{contracttype, Address};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Manifest,    // Stores the current active Manifest (Persistent)
    Owner,       // Stores the owner address (Persistent)
    Version,     // Stores the current manifest version number (Instance)
}
/* - Manifest: Stores the core policy JSON-equivalent struct.
- Owner: The only address authorized to update the manifest.
- Version: Incremental counter for manifest updates.
*/
