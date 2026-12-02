use js_sys::{Array, Date, JSON, Object, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use crate::state::AppState;
const KEY:&str="kartu-musik:projects:v1";
#[derive(Clone,Debug)]
pub struct ProjectRecord{pub id:String,pub title:String,pub artist:String,pub template_id:String,pub bg_top:String,pub bg_bottom:String,pub created_at:String}
fn storage()->Option<web_sys::Storage>{web_sys::window()?.local_storage().ok().flatten()}
fn set(obj:&Object,key:&str,value:&str){let _=Reflect::set(obj,&JsValue::from_str(key),&JsValue::from_str(value));}
fn get(obj:&JsValue,key:&str)->String{Reflect::get(obj,&JsValue::from_str(key)).ok().and_then(|v|v.as_string()).unwrap_or_default()}
pub fn load_projects()->Vec<ProjectRecord>{
 let Some(raw)=storage().and_then(|s|s.get_item(KEY).ok().flatten()) else{return Vec::new()};
 let Ok(parsed)=JSON::parse(&raw) else{return Vec::new()};
 let Some(items)=parsed.dyn_ref::<Array>() else{return Vec::new()};
 items.iter().filter_map(|item|{if !item.is_object(){return None}Some(ProjectRecord{id:get(&item,"id"),title:get(&item,"title"),artist:get(&item,"artist"),template_id:get(&item,"template_id"),bg_top:get(&item,"bg_top"),bg_bottom:get(&item,"bg_bottom"),created_at:get(&item,"created_at")})}).collect()
}
fn record_object(p:&ProjectRecord)->Object{let o=Object::new();set(&o,"id",&p.id);set(&o,"title",&p.title);set(&o,"artist",&p.artist);set(&o,"template_id",&p.template_id);set(&o,"bg_top",&p.bg_top);set(&o,"bg_bottom",&p.bg_bottom);set(&o,"created_at",&p.created_at);o}
pub fn save_project(state:&AppState,template_id:&str)->bool{
 let Some(store)=storage() else{return false};let items=Array::new();
 for p in load_projects(){items.push(&record_object(&p));}
 let now=Date::now();let id=(now as u64).to_string();let created_at=Date::new_0().to_iso_string().as_string().unwrap_or_default();
 let p=ProjectRecord{id,title:state.title.clone(),artist:state.artist.clone(),template_id:template_id.to_string(),bg_top:state.theme.bg_top.clone(),bg_bottom:state.theme.bg_bottom.clone(),created_at};
 items.unshift(&record_object(&p));
 let Ok(json)=JSON::stringify(&items) else{return false};let Some(json)=json.as_string() else{return false};store.set_item(KEY,&json).is_ok()
}
pub fn delete_project(id:&str)->bool{
 let Some(store)=storage() else{return false};let items=Array::new();
 for p in load_projects().into_iter().filter(|p|p.id!=id){items.push(&record_object(&p));}
 let Ok(json)=JSON::stringify(&items) else{return false};let Some(json)=json.as_string() else{return false};store.set_item(KEY,&json).is_ok()
}
