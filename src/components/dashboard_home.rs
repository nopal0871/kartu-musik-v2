use leptos::*;
use crate::state::AppState;
use crate::storage::{delete_project,load_projects,ProjectRecord};
#[component]
pub fn ProjectDashboard(state:RwSignal<AppState>,template_id:RwSignal<String>,on_new:Callback<()>,on_open:Callback<()>)->impl IntoView{
 let projects=create_rw_signal(load_projects());
 let on_new_empty=on_new.clone();
 view!{
 <section class="home-dashboard">
  <div class="home-heading"><div><p class="eyebrow">"RUANG KREASI PRIBADI"</p><h2>"Semua kartu musikmu, satu tempat."</h2><p class="home-subtitle">"Mulai dari template, susun tampilan, lalu simpan project di perangkatmu."</p></div>
   <button class="btn primary create-project" type="button" on:click=move |_| on_new.call(())><span aria-hidden="true">"＋"</span>" Buat project"</button>
  </div>
  <div class="home-section-head"><div><h3>"Riwayat project"</h3><p>"Project yang tersimpan di browser ini."</p></div><span class="project-count">{move || format!("{} project",projects.get().len())}</span></div>
  <Show when=move || !projects.get().is_empty() fallback=move ||view!{
   <div class="empty-projects"><div class="empty-icon" aria-hidden="true">"♫"</div><h3>"Belum ada project"</h3><p>"Project yang kamu simpan akan muncul di sini. Mulai dengan template iOS."</p><button class="btn primary" type="button" on:click=move |_| on_new_empty.call(())>"Buat kartu musik pertama"</button></div>
  }>
   <div class="project-grid">
    <For each=move || projects.get() key=|p|p.id.clone() children=move |p:ProjectRecord|{
     let open_p=p.clone();let delete_id=p.id.clone();let open_callback=on_open.clone();let title=if p.title.trim().is_empty(){"Tanpa judul".to_string()}else{p.title.clone()};
     let template_label=if p.template_id=="ios"{"TEMPLATE IOS".to_string()}else{p.template_id.to_uppercase()};
     let date=p.created_at.chars().take(10).collect::<String>();
     view!{
      <article class="project-card">
       <button class="project-preview" type="button" on:click=move |_|{
        state.update(|s|{s.title=open_p.title.clone();s.artist=open_p.artist.clone();s.template_id=open_p.template_id.clone();s.theme.bg_top=open_p.bg_top.clone();s.theme.bg_bottom=open_p.bg_bottom.clone();});
        template_id.set(open_p.template_id.clone());open_callback.call(());
       }>
        <div class="mini-card-art"><span class="mini-note">"♫"</span><span class="mini-title">{p.title.clone()}</span><span class="mini-artist">{p.artist.clone()}</span><span class="mini-progress"></span></div><span class="project-template">{template_label}</span>
       </button>
       <div class="project-meta"><div class="project-copy"><strong>{title}</strong><span>{p.artist.clone()}</span></div>
        <button class="icon-btn" type="button" aria-label="Hapus project" on:click=move |_|{let _=delete_project(&delete_id);projects.set(load_projects());}>"×"</button>
       </div><div class="project-date">{date}</div>
      </article>
     }
    }/>
   </div>
  </Show>
  <p class="privacy-note"><span aria-hidden="true">"●"</span>" Tersimpan hanya di browser ini. Data project tidak dikirim ke server."</p>
 </section>
 }
}
