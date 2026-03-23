#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

mod storage_types;
mod errors;
mod events;

use storage_types::DataKey;
use errors::VaultError;

#[contracttype]
#[derive(Clone, Debug)]
pub struct Manifest {
    pub owner: Address,
    pub agent: Address,
    pub max_single_tx: i128,
}

#[contract]
pub struct ManifestVault;

#[contractimpl]
impl ManifestVault {
    pub fn init(e: Env, owner: Address) {
        if e.storage().persistent().has(&DataKey::Owner) {
            panic!("Already initialized");
        }
        e.storage().persistent().set(&DataKey::Owner, &owner);
        e.storage().instance().set(&DataKey::Version, &0u32);
    }

    pub fn update_manifest(e: Env, new_manifest: Manifest) {
        let owner: Address = e.storage().persistent().get(&DataKey::Owner).unwrap();
        owner.require_auth();
        
        // 1. Verify caller is the registered owner.
        // 2. Overwrite the existing manifest in persistent storage.
        // 3. Increment the version counter in instance storage.
        // 4. Emit update event for indexing.
        
        e.storage().persistent().set(&DataKey::Manifest, &new_manifest);
        let version: u32 = e.storage().instance().get(&DataKey::Version).unwrap();
        e.storage().instance().set(&DataKey::Version, &(version + 1));
        
        events::manifest_updated(&e, owner, version + 1);
    }

    pub fn get_manifest(e: Env) -> Manifest {
        e.storage().persistent().get(&DataKey::Manifest).expect("Manifest not set")
    }
}
