use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum VaultError {
    NotAuthorized = 1,      // Thrown when a non-owner tries to update the manifest.
    InvalidManifest = 2,    // Thrown if the manifest structure is corrupted.
    AlreadyInitialized = 3, // Thrown if initialization is called twice.
}
