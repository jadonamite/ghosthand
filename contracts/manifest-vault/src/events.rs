use soroban_sdk::{symbol_short, Address, Env, Symbol};

pub fn manifest_updated(e: &Env, owner: Address, version: u32) {
    let topics = (symbol_short!("updated"), owner);
    e.events().publish(topics, version);
}
/*
Emitted whenever the owner updates the policy manifest.
*/
