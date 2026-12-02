use leptos::*;
use crate::state::AppState;
use crate::storage::{delete_project, load_projects, ProjectRecord};

#[component]
pub fn ProjectDashboard(
    state: RwSignal<AppState>,
    template_id: RwSignal<String>,
    on_new: Callback<()>,
    on_open: Callback<()>,
) -> impl IntoView {
    let projects = create_rw_signal(load_projects());
    let refresh = move || projects.set(load_projects());

    view! {
        <section class="home-dashboard">
            <div class="home-heading">
                <div>
                    <p class="eyebrow">"RUANG KREASI PRIBADI"</p>
                    <h2>"Semua kartu musikmu, satu tempat."</h2>
                    <p class="home-subtitle">"Mulai dari template, susun tampilan, lalu simpan project di perangkatmu."</p>
                </div>
                <button class="btn primary create-project" type="button" on:click=move |_| on_new.call(())>
                    <span aria-hidden="true">"＋"</span>" Buat project"
                </button>
            </div>

            <div class="home-section-head">
                <div>
                    <h3>"Riwayat project"</h3>
                    <p>"Project yang tersimpan di browser ini."</p>
                </div>
                <span class="project-count">{move || format!("{} project", projects.get().len())}</span>
            </div>

            <Show
                when=move || !projects.get().is_empty()
                fallback=|| view! {
                    <div class="empty-projects">
                        <div class="empty-icon" aria-hidden="true">"♫"</div>
                        <h3>"Belum ada project"</h3>
                        <p>"Project yang kamu simpan akan muncul di sini. Mulai dengan template iOS."</p>
                        <button class="btn primary" type="button" on:click=move |_| on_new.call(())>
                            "Buat kartu musik pertama"
                        </button>
                    </div>
                }
            >
                <div class="project-grid">
                    <For
                        each=move || projects.get()
                        key=|project| project.id.clone()
                        children=move |project: ProjectRecord| {
                            let record = project.clone();
                            let open_record = project.clone();
                            let delete_id = project.id.clone();
                            view! {
                                <article class="project-card">
                                    <button class="project-preview" type="button"
                                        on:click=move |_| {
                                            state.update(|s| {
                                                s.title = open_record.title.clone();
                                                s.artist = open_record.artist.clone();
                                                s.template_id = open_record.template_id.clone();
                                                s.theme.bg_top = open_record.bg_top.clone();
                                                s.theme.bg_bottom = open_record.bg_bottom.clone();
                                            });
                                            template_id.set(open_record.template_id.clone());
                                            on_open.call(());
                                        }>
                                        <div class="mini-card-art">
                                            <span class="mini-note">"♫"</span>
                                            <span class="mini-title">{record.title.clone()}</span>
                                            <span class="mini-artist">{record.artist.clone()}</span>
                                            <span class="mini-progress"></span>
                                        </div>
                                        <span class="project-template">{if record.template_id == "ios" { "TEMPLATE IOS" } else { record.template_id.to_uppercase().as_str() }}</span>
                                    </button>
                                    <div class="project-meta">
                                        <div class="project-copy">
                                            <strong>{if record.title.trim().is_empty() { "Tanpa judul" } else { record.title.as_str() }}</strong>
                                            <span>{record.artist.clone()}</span>
                                        </div>
                                        <button class="icon-btn" type="button" aria-label="Hapus project"
                                            on:click=move |_| {
                                                let _ = delete_project(&delete_id);
                                                refresh();
                                            }>"×"</button>
                                    </div>
                                    <div class="project-date">{record.created_at.chars().take(10).collect::<String>()}</div>
                                </article>
                            }
                        }
                    />
                </div>
            </Show>
            <p class="privacy-note"><span aria-hidden="true">"●"</span>" Tersimpan hanya di browser ini. Data project tidak dikirim ke server."</p>
        </section>
    }
}
