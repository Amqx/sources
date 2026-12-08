use aidoku::{
    alloc::String,
    imports::defaults::{DefaultValue, defaults_get, defaults_set},
};

const IMAGE_SERVER: &str = "imageServer";
// The fork's own MangaKatana stored the same server values under this key.
const LEGACY_IMAGE_SERVER: &str = "serverPreference";

pub fn image_server() -> String {
    defaults_get::<String>(IMAGE_SERVER).unwrap_or_default()
}

/// Carries a server picked under the legacy key over to the current one, once.
pub fn migrate_legacy() {
    let Some(legacy) = defaults_get::<String>(LEGACY_IMAGE_SERVER) else {
        return;
    };
    if !legacy.is_empty() && image_server().is_empty() {
        defaults_set(IMAGE_SERVER, DefaultValue::String(legacy));
    }
    defaults_set(LEGACY_IMAGE_SERVER, DefaultValue::Null);
}
