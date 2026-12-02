use std::rc::Rc;
use leptos::*;
use crate::components::dashboard::Dashboard;
use crate::components::dashboard_home::ProjectDashboard;
use crate::components::export_sheet::ExportSheet;
use crate::components::player::PlayerStage;
use crate::exporter::ExportOptions;
use crate::renderer::AudioController;
use crate::state::AppState;
use crate::storage::save_project;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View { Home, Editor, Player }

#[component]
pub fn App() -> impl IntoView {
 let state=create_rw_signal(AppState::default());
 let template_id=create_rw_signal("ios".to_string());
 let orientation=create_rw_signal(true);
 let view=create_rw_signal(View::Home);
 let audio_ctrl: RwSignal<Option<Rc<AudioController>>>=create_rw_signal(None);
 let audio_bytes: RwSignal<Option<Vec<u8>>>=create_rw_signal(None);
 let state_snapshot: RwSignal<Option<AppState>>=create_rw_signal(None);
 let export_open=create_rw_signal(false);
 let export_opts=create_rw_signal(ExportOptions::from_resolution(720));
 let toast=create_rw_signal(String::new());
 create_effect(move |_| { let selected=template_id.get(); state.update(|s| s.template_id=selected); });

 let on_new=Callback::from(move |_| {state.set(AppState::default());template_id.set("ios".to_string());view.set(View::Editor);});
 let on_open=Callback::from(move |_| view.set(View::Editor));
 let on_home=Callback::from(move |_| view.set(View::Home));
 let on_go_player=Callback::from(move |_| view.set(View::Player));
 let on_export=Callback::from(move |_| {state_snapshot.set(Some(state.get_untracked()));export_open.set(true);});
 let on_save=Callback::from(move |_| {
   if save_project(&state.get_untracked(),&template_id.get_untracked()) {
     toast.set("Project tersimpan di perangkat ini".to_string());
   } else {toast.set("Penyimpanan lokal gagal. Periksa ruang penyimpanan browser.".to_string());}
 });

 view! {
  <div class="wrap">
   <header class="top">
    <button class="brand brand-button" type="button" on:click=move |_| on_home.call(())>
     <span class="brand-mark" aria-hidden="true">"♫"</span>
     <span><h1>"Kartu Musik"</h1><p>"Buat kartu dari musik yang kamu suka."</p></span>
    </button>
    <Show when=move || view.get()!=View::Home>
     <nav class="steps" aria-label="Navigasi project">
      <button class="step" type="button" on:click=move |_| on_home.call(())>"Dashboard"</button>
      <span class="step" aria-current=move || if view.get()==View::Editor {Some("step")} else {None}>"Editor"</span>
      <span class="step" aria-current=move || if view.get()==View::Player {Some("step")} else {None}>"Player"</span>
     </nav>
    </Show>
    <Show when=move || view.get()==View::Editor>
     <button class="btn primary small" type="button" on:click=move |_| on_save.call(())>"Simpan project"</button>
    </Show>
   </header>
   <main>
    <Show when=move || view.get()==View::Home>
     <ProjectDashboard state=state template_id=template_id on_new=on_new on_open=on_open/>
    </Show>
    <Show when=move || view.get()==View::Editor>
     <div class="dash">
      <Dashboard state=state template_id=template_id orientation=orientation audio_ctrl=audio_ctrl audio_bytes=audio_bytes on_go_player=on_go_player on_export=on_export/>
      <aside class="preview"><div class="stage-wrap"><PlayerStage state=state audio=audio_ctrl/></div><p class="cap">"Pratinjau 9:16"</p></aside>
     </div>
    </Show>
    <Show when=move || view.get()==View::Player>
     <div class="player">
      <div class="stage-wrap"><PlayerStage state=state audio=audio_ctrl/></div>
      <div class="actions">
       <button type="button" class="btn" on:click=move |_| view.set(View::Editor)>"Kembali ke editor"</button>
       <button type="button" class="btn primary" on:click=move |_| on_export.call(())>"Simpan video"</button>
      </div>
     </div>
    </Show>
   </main>
  </div>
  <Show when=move || !toast.get().is_empty()>
   <div id="toast" role="status">{move || toast.get()}
    <button type="button" class="toast-close" on:click=move |_| toast.set(String::new())>"×"</button>
   </div>
  </Show>
  <ExportSheet open=export_open template_id=template_id state_snapshot=state_snapshot audio_bytes=audio_bytes options=export_opts/>
 }
}
