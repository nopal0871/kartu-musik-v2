use js_sys::{Array, Date, JSON, Object, Reflect};
use wasm_bindgen::JsValue;
use crate::state::AppState;

const KEY: &str = "kartu-musik:projects:v1";

#[derive(Clone, Debug)]
pub struct ProjectRecord {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub template_id: String,
    pub bg_top: String,
    pub bg_bottom: String,
    pub created_at: String,
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

fn set(obj: &Object, key: &str, value: &str) {
    let _ = Reflect::set(obj, &JsValue::from_str(key), &JsValue::from_str(value));
}

fn get(obj: &JsValue, key: &str) -> String {
    Reflect::get(obj, &JsValue::from_str(key))
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_default()
}

pub fn load_projects() -> Vec<ProjectRecord> {
    let Some(raw) = storage().and_then(|s| s.get_item(KEY).ok().flatten()) else {
        return Vec::new();
    };
    let Ok(parsed) = JSON::parse(&raw) else { return Vec::new() };
    let Some(items) = parsed.dyn_ref::<Array>() else { return Vec::new() };

    items.iter().filter_map(|item| {
        if !item.is_object() { return None; }
        Some(ProjectRecord {
            id: get(&item, "id"),
            title: get(&item, "title"),
            artist: get(&item, "artist"),
            template_id: get(&item, "template_id"),
            bg_top: get(&item, "bg_top"),
            bg_bottom: get(&item, "bg_bottom"),
            created_at: get(&item, "created_at"),
        })
    }).collect()
}

pub fn save_project(state: &AppState, template_id: &str) -> bool {
    let Some(storage) = storage() else { return false };
    let items = Array::new();
    for record in load_projects() {
        let obj = Object::new();
        set(&obj, "id", &record.id);
        set(&obj, "title", &record.title);
        set(&obj, "artist", &record.artist);
        set(&obj, "template_id", &record.template_id);
        set(&obj, "bg_top", &record.bg_top);
        set(&obj, "bg_bottom", &record.bg_bottom);
        set(&obj, "created_at", &record.created_at);
        items.push(&obj);
    }

    let obj = Object::new();
    let id = Date::now().to_string(10);
    let created_at = Date::new_0().to_iso_string().as_string().unwrap_or_default();
    set(&obj, "id", &id);
    set(&obj, "title", &state.title);
    set(&obj, "artist", &state.artist);
    set(&obj, "template_id", template_id);
    set(&obj, "bg_top", &state.theme.bg_top);
    set(&obj, "bg_bottom", &state.theme.bg_bottom);
    set(&obj, "created_at", &created_at);
    items.unshift(&obj);

    let Ok(json) = JSON::stringify(&items) else { return false };
    let Some(json) = json.as_string() else { return false };
    storage.set_item(KEY, &json).is_ok()
}

pub fn delete_project(id: &str) -> bool {
    let Some(storage) = storage() else { return false };
    let items = Array::new();
    for record in load_projects().into_iter().filter(|p| p.id != id) {
        let obj = Object::new();
        set(&obj, "id", &record.id);
        set(&obj, "title", &record.title);
        set(&obj, "artist", &record.artist);
        set(&obj, "template_id", &record.template_id);
        set(&obj, "bg_top", &record.bg_top);
        set(&obj, "bg_bottom", &record.bg_bottom);
        set(&obj, "created_at", &record.created_at);
        items.push(&obj);
    }
    let Ok(json) = JSON::stringify(&items) else { return false };
    let Some(json) = json.as_string() else { return false };
    storage.set_item(KEY, &json).is_ok()
}
