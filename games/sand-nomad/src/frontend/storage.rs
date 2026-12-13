//! What is kept between visits: the browser's `localStorage` on the web,
//! quad-storage's data file natively (`local.data`, gitignored).

/// The voyage under way, as [`Journey::save`](crate::journey::Journey::save)
/// writes it.
pub const VOYAGE: &str = "sand-nomad/voyage";
/// Set once the player has been through how to play.
pub const READ: &str = "sand-nomad/read-how-to-play";

pub fn get(key: &str) -> Option<String> {
    quad_storage::STORAGE.lock().ok()?.get(key)
}

pub fn set(key: &str, value: &str) {
    if let Ok(mut storage) = quad_storage::STORAGE.lock() {
        storage.set(key, value);
    }
}

pub fn remove(key: &str) {
    if let Ok(mut storage) = quad_storage::STORAGE.lock() {
        storage.remove(key);
    }
}
