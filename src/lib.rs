use leptos::prelude::*;
use leptos_meta::{provide_meta_context, Meta, Title};
use leptos_router::{
    components::{Route, Router, Routes, A},
    path,
};
use serde::{Deserialize, Serialize};

mod fetch_json;
mod graph;
mod hadith;
pub mod hadith_store;
pub mod quran_store;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct PairQuery {
    pub hadith_id: Option<String>,
    pub ayah_reference: Option<String>,
    pub narrator: String,
    pub search: String,
    pub topic: String,
    pub surah: String,
    pub score_method: String,
    pub min_score: f32,
    #[serde(default)]
    pub min_embedding: f32,
    #[serde(default)]
    pub min_tfidf: f32,
    pub sort_by: Option<(Column, Direction)>,
    pub page: usize,
    pub page_size: usize,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub enum Column {
    Hadith,
    Topic,
    Ayah,
    Narrator,
    Embedding,
    Tfidf,
    EmbeddingExcess,
    TfidfExcess,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub enum Direction {
    Desc,
    Asc,
}

impl PairQuery {
    fn cycle(&mut self, column: Column) {
        self.sort_by = match self.sort_by {
            Some((current, Direction::Desc)) if current == column => Some((column, Direction::Asc)),
            Some((current, Direction::Asc)) if current == column => None,
            _ => Some((column, Direction::Desc)),
        };
        self.page = 1;
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PairRow {
    pub hadith_id: String,
    pub topic_id: u32,
    pub narrator: String,
    pub surah_number: u32,
    pub ayah_number: u32,
    pub hadith_arabic: String,
    pub hadith_matn: String,
    pub ayah_reference: String,
    pub surah_name: String,
    pub ayah_translation: String,
    pub quran_arabic: String,
    pub topic_label: String,
    pub embedding_similarity: f32,
    pub tfidf_similarity: f32,
    pub embedding_excess: f32,
    pub tfidf_excess: f32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PairPage {
    pub rows: Vec<PairRow>,
    pub total_rows: usize,
    pub page: usize,
    pub page_size: usize,
    pub total_pages: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct NarratorCount {
    pub name: String,
    pub hadith_count: usize,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SurahCount {
    pub name: String,
    pub pair_count: usize,
    pub ayah_count: usize,
    pub strong_ayah_count: usize,
    pub narrators: Vec<NarratorSegment>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct NarratorSegment {
    pub name: String,
    pub count: usize,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct TopicCount {
    pub label: String,
    pub hadith_count: usize,
    pub narrators: Vec<NarratorSegment>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct KitabTopicCount {
    pub label: String,
    pub pair_count: usize,
    pub share_pct: f32,
    pub narrators: Vec<NarratorSegment>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SurahTopicCount {
    pub surah_name: String,
    pub topic_label: String,
    pub pair_count: usize,
    pub narrators: Vec<NarratorSegment>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct TopicSurahRow {
    pub topic_label: String,
    pub counts: Vec<usize>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DashboardSummary {
    pub pair_count: usize,
    pub hadith_count: usize,
    pub ayah_count: usize,
    pub strong_pair_count: usize,
    pub strong_hadith_count: usize,
    pub strong_ayah_count: usize,
    pub strong_lex_count: usize,
    pub strong_top_topics: Vec<(String, usize)>,
    pub strong_narrator_rows: Vec<(String, usize, usize)>,
    pub topic_surah_matrix: Vec<TopicSurahRow>,
    pub surah_topic_total: usize,
    pub legend_narrators: Vec<String>,
    pub narrator_counts: Vec<NarratorCount>,
    pub surah_counts: Vec<SurahCount>,
    pub surah_filter_options: Vec<String>,
    pub surah_topic_counts: Vec<SurahTopicCount>,
    pub topic_counts: Vec<TopicCount>,
    pub kitab_topic_counts: Vec<KitabTopicCount>,
    pub embedding_histogram: Vec<usize>,
    pub tfidf_histogram: Vec<usize>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct ScoreFilter {
    pub score_method: String,
    pub min_score: f32,
}

impl ScoreFilter {
    fn normalized_min(&self) -> f32 {
        if self.min_score.is_finite() {
            self.min_score.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    pub fn is_active(&self) -> bool {
        self.normalized_min() > 0.0
    }

    fn from_params(params: &leptos_router::params::ParamsMap) -> Self {
        Self {
            score_method: params.get("score_method").unwrap_or_default(),
            min_score: parse_min_score(params),
        }
    }

    fn push_params(&self, params: &mut Vec<String>) {
        let method = self.score_method.trim();
        let min = self.normalized_min();
        if !method.is_empty() && min > 0.0 {
            params.push(format!("score_method={}", encode_query_component(method)));
        }
        if min > 0.0 {
            params.push(format!("min_score={min:.2}"));
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct TopicBreakdown {
    pub pair_count: usize,
    pub hadith_count: usize,
    pub legend_narrators: Vec<String>,
    pub narrator_counts: Vec<NarratorCount>,
    pub topic_counts: Vec<TopicCount>,
    pub kitab_topic_counts: Vec<KitabTopicCount>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SurahBreakdown {
    pub pair_count: usize,
    pub narrators: Vec<String>,
    pub surah_counts: Vec<SurahCount>,
    pub surah_topic_counts: Vec<SurahTopicCount>,
}

pub async fn get_dashboard_summary() -> Result<DashboardSummary, String> {
    crate::quran_store::summary().await
}

pub async fn get_filtered_dashboard_summary(query: PairQuery) -> Result<DashboardSummary, String> {
    crate::quran_store::filtered_summary(query).await
}

pub async fn get_topic_breakdown(filter: ScoreFilter) -> Result<TopicBreakdown, String> {
    crate::quran_store::topic_breakdown(&filter).await
}

pub async fn get_surah_breakdown(filter: ScoreFilter) -> Result<SurahBreakdown, String> {
    crate::quran_store::surah_breakdown(&filter).await
}

pub async fn get_pair_page(query: PairQuery) -> Result<PairPage, String> {
    crate::quran_store::query_pairs(query).await
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    view! {
        <Title text="Dashboard Similarity Qur'an–Hadis" />
        <Meta name="description" content="Eksplorasi pasangan ayat Al-Qur'an dan hadis Shahih Al-Bukhari." />
        <Router>
            <aside class="wide-notice">
                <h2>"Buka dashboard di layar yang lebih lebar"</h2>
                <p>"Gunakan komputer, laptop, atau perbesar jendela browser untuk melihat seluruh data dengan nyaman."</p>
            </aside>
            <div class="dashboard-layout">
                <header class="top-bar">
                    <A scroll=false attr:class="brand" attr:aria-label="Indeks Hadis, kembali ke awal" href="/">
                        <span class="brand-mark">"ح"</span>
                        <span class="brand-name">"Indeks"<small>"Hadis & Ayat"</small></span>
                    </A>
                    <nav class="top-nav" aria-label="Navigasi dashboard">
                        <A scroll=false href="/" attr:class="nav-link" attr:title="Dasbor hadis" attr:aria-label="Dasbor hadis"><span aria-hidden="true">"◎"</span><span class="nav-text">"Dasbor hadis"</span></A>
                        <A scroll=false href="/graf-hadis" attr:class="nav-link" attr:title="Graf hadis" attr:aria-label="Graf hadis"><span aria-hidden="true">"◈"</span><span class="nav-text">"Graf hadis"</span></A>
                        <A scroll=false href="/analitik" attr:class="nav-link" attr:title="Hadits x Quran" attr:aria-label="Hadits x Quran"><span aria-hidden="true">"◉"</span><span class="nav-text">"Hadits x Quran"</span></A>
                        <A scroll=false href="/graf" attr:class="nav-link" attr:title="Graf hubungan" attr:aria-label="Graf hubungan"><span aria-hidden="true">"⤨"</span><span class="nav-text">"Graf hubungan"</span></A>
                    </nav>
                </header>
                <main class="page-shell">
                    <Routes fallback=|| view! { <p class="error" role="alert">"Halaman tidak ditemukan."</p> }>
                        <Route path=path!("/") view=hadith::HadithDashboardPage />
                        <Route path=path!("/analitik") view=AnalyticsPage />
                        <Route path=path!("/hadis") view=hadith::HadithDashboardPage />
                        <Route path=path!("/tabel") view=AnalyticsPage />
                        <Route path=path!("/graf") view=graph::GraphPage />
                        <Route path=path!("/graf-hadis") view=graph::HadithGraphPage />
                        <Route path=path!("/topik") view=TopicPage />
                        <Route path=path!("/surah") view=SurahPage />
                    </Routes>
                </main>
            </div>
        </Router>
    }
}
fn scroll_to_table() {
    #[cfg(target_arch = "wasm32")]
    if let Some(el) = leptos::prelude::document().get_element_by_id("tabel") {
        el.scroll_into_view_with_bool(true);
    }
}

#[component]
fn AnalyticsPage() -> impl IntoView {
    let query_map = leptos_router::hooks::use_query_map();
    let initial_params = query_map.get_untracked();
    let initial_pair_query = PairQuery {
        page: 1,
        page_size: 50,
        hadith_id: initial_params.get("hadis"),
        ayah_reference: initial_params.get("ayat"),
        ..pair_query_from_params(&initial_params)
    };
    let (pair_query, set_pair_query) = signal(initial_pair_query.clone());
    let threshold_emb =
        RwSignal::new((initial_pair_query.min_embedding.clamp(0.0, 1.0) * 100.0).round() as usize);
    let threshold_tfidf =
        RwSignal::new((initial_pair_query.min_tfidf.clamp(0.0, 1.0) * 100.0).round() as usize);
    Effect::new(move |_| {
        let params = query_map.get();
        let next = PairQuery {
            page: 1,
            page_size: 50,
            hadith_id: params.get("hadis"),
            ayah_reference: params.get("ayat"),
            ..pair_query_from_params(&params)
        };
        if pair_query.get_untracked() != next {
            threshold_emb.set((next.min_embedding.clamp(0.0, 1.0) * 100.0).round() as usize);
            threshold_tfidf.set((next.min_tfidf.clamp(0.0, 1.0) * 100.0).round() as usize);
            set_pair_query.set(next);
        }
    });
    Effect::new(move |_| {
        let q = pair_query.get();
        let next_emb = (q.min_embedding.clamp(0.0, 1.0) * 100.0).round() as usize;
        let next_tfidf = (q.min_tfidf.clamp(0.0, 1.0) * 100.0).round() as usize;
        if threshold_emb.get_untracked() != next_emb {
            threshold_emb.set(next_emb);
        }
        if threshold_tfidf.get_untracked() != next_tfidf {
            threshold_tfidf.set(next_tfidf);
        }
    });
    let summary = LocalResource::new(move || get_filtered_dashboard_summary(pair_query.get()));
    let on_commit_emb = Callback::new(move |pct: usize| {
        set_pair_query.update(|q| {
            q.min_embedding = pct as f32 / 100.0;
            q.page = 1;
        });
    });
    let on_commit_tfidf = Callback::new(move |pct: usize| {
        set_pair_query.update(|q| {
            q.min_tfidf = pct as f32 / 100.0;
            q.page = 1;
        });
    });
    let on_select_narrator = Callback::new(move |narrator_name: String| {
        set_pair_query.update(|q| {
            if q.narrator == narrator_name {
                q.narrator.clear();
            } else {
                q.narrator = narrator_name;
            }
            q.page = 1;
        });
    });
    let on_select_topic = Callback::new(
        move |(topic_name, narrator_opt): (String, Option<String>)| {
            let should_scroll = narrator_opt.is_none();
            set_pair_query.update(|q| {
                if let Some(n) = narrator_opt {
                    if q.topic == topic_name && q.narrator == n {
                        q.narrator.clear();
                    } else {
                        q.topic = topic_name;
                        q.narrator = n;
                    }
                } else if q.topic == topic_name {
                    q.topic.clear();
                } else {
                    q.topic = topic_name;
                }
                q.page = 1;
            });
            if should_scroll {
                scroll_to_table();
            }
        },
    );
    let on_select_surah = Callback::new(
        move |(surah_name, narrator_opt): (String, Option<String>)| {
            set_pair_query.update(|q| {
                if let Some(n) = narrator_opt {
                    if q.surah == surah_name && q.narrator == n {
                        q.narrator.clear();
                    } else {
                        q.surah = surah_name;
                        q.narrator = n;
                    }
                } else if q.surah == surah_name {
                    q.surah.clear();
                } else {
                    q.surah = surah_name;
                }
                q.page = 1;
            });
        },
    );
    view! {
            <Transition fallback=|| view! { <p class="loading">"Memuat ringkasan dataset…"</p> }>
                {move || Suspend::new(async move {
                    match summary.await {
                        Ok(summary) => {
                            let active_q = pair_query.get_untracked();
                            let eval_emb = if active_q.min_embedding > 0.0 {
                                active_q.min_embedding
                            } else {
                                0.80
                            };
                            let eval_tfidf = if active_q.min_tfidf > 0.0 {
                                active_q.min_tfidf
                            } else {
                                0.10
                            };
                            let emb_label = format!("{eval_emb:.2}").replace('.', ",");
                            let tfidf_label = format!("{eval_tfidf:.2}").replace('.', ",");
                            let lex_pct = summary.strong_lex_count as f32
                                / summary.strong_pair_count.max(1) as f32
                                * 100.0;
                            let no_lex_count = summary
                                .strong_pair_count
                                .saturating_sub(summary.strong_lex_count);
                            let no_lex_pct = if summary.strong_pair_count > 0 { 100.0 - lex_pct } else { 0.0 };
                            let strong_pct = summary.strong_pair_count as f32
                                / summary.pair_count.max(1) as f32
                                * 100.0;
                            let max_strong_n = summary
                                .strong_narrator_rows
                                .iter()
                                .map(|r| r.1)
                                .max()
                                .unwrap_or(1)
                                .max(1) as f32;
                            let total_strong_n = summary.strong_pair_count.max(1) as f32;
                            let active_topic = (!active_q.topic.is_empty()).then(|| active_q.topic.clone());
                            let active_surah = (!active_q.surah.is_empty()).then(|| active_q.surah.clone());
                            let active_narrator = (!active_q.narrator.is_empty()).then(|| active_q.narrator.clone());
                            let selected_topic_index = active_topic.as_deref().and_then(|t| {
                                summary.topic_counts.iter().position(|item| item.label == t)
                            });
                            let matrix_surahs: Vec<String> = summary
                                .surah_counts
                                .iter()
                                .take(12)
                                .map(|s| s.name.clone())
                                .collect();
                            let max_cell = summary
                                .topic_surah_matrix
                                .iter()
                                .flat_map(|r| r.counts.iter().copied())
                                .max()
                                .unwrap_or(1)
                                .max(1) as f32;
                            view! {
                            <header class="corpus-header">
                                <div class="corpus-title">
                                    <h1>"Hadits x Quran"</h1>
                                </div>
                                <dl class="corpus-stats">
                                    <div>
                                        <dt>"Pasangan hadis dan ayat"</dt>
                                        <dd>{jumlah(summary.pair_count)}</dd>
                                    </div>
                                    <div>
                                        <dt>"Hadis terhubung"</dt>
                                        <dd>{jumlah(summary.hadith_count)}</dd>
                                    </div>
                                    <div>
                                        <dt>"Ayat terhubung"</dt>
                                        <dd>{jumlah(summary.ayah_count)}</dd>
                                    </div>
                                </dl>
                            </header>
                            <section class="analysis" id="distribusi" aria-label="Distribusi skor">
                                <div class="section-heading">
                                    <div><h2>"Sebaran skor kemiripan"</h2></div>
                                </div>
                                <div class="charts">
                                    <Histogram title="Embedding" bins=summary.embedding_histogram.clone() threshold=threshold_emb on_commit=Some(on_commit_emb) />
                                    <Histogram title="TF-IDF" bins=summary.tfidf_histogram.clone() threshold=threshold_tfidf on_commit=Some(on_commit_tfidf) />
                                </div>
                            </section>
                            <section class="insight-section" id="validasi" aria-label="Validasi silang dan pasangan kuat per perawi">
                                <div class="section-heading">
                                    <div><h2>"Validasi silang Embedding vs TF-IDF"</h2></div>
                                </div>
                                <div class="insight-grid validation-grid">
                                    <figure class="insight-card validation-card">
                                        <figcaption>{format!("{} pasangan Embedding ≥ {emb_label}", jumlah(summary.strong_pair_count))}</figcaption>
                                        <div class="split-bar" role="img" aria-label=format!("Proporsi pasangan embedding ≥ {emb_label} menurut kekuatan TF-IDF")>
                                            <span class="split-lex" style=format!("width: {lex_pct:.1}%") data-tip=format!("Leksikal kuat (TF-IDF ≥ {tfidf_label}): {} ({lex_pct:.1}%)", jumlah(summary.strong_lex_count))></span>
                                            <span class="split-nolex" style=format!("width: {no_lex_pct:.1}%") data-tip=format!("Dominan semantik (TF-IDF < {tfidf_label}): {} ({no_lex_pct:.1}%)", jumlah(no_lex_count))></span>
                                        </div>
                                        <div class="validation-stats">
                                            <div>
                                                <i style="background: #12665e"></i>
                                                <span>{format!("Leksikal ikut kuat (TF-IDF ≥ {tfidf_label})")}</span>
                                                <strong>{format!("{} ({lex_pct:.1}%)", jumlah(summary.strong_lex_count))}</strong>
                                            </div>
                                            <div>
                                                <i style="background: #ae482d"></i>
                                                <span>{format!("Dominan semantik (TF-IDF < {tfidf_label})")}</span>
                                                <strong>{format!("{} ({no_lex_pct:.1}%)", jumlah(no_lex_count))}</strong>
                                            </div>
                                        </div>
                                        <div class="consensus-box">
                                            <p>
                                                <strong>{format!("{} ({strong_pct:.2}%)", jumlah(summary.strong_pair_count))}</strong>
                                                " dari "
                                                {jumlah(summary.pair_count)}
                                                " pasangan mencapai "
                                                <em>{format!("Embedding ≥ {emb_label}")}</em>
                                            </p>
                                            <div class="consensus-chips">
                                                {summary.strong_top_topics.into_iter().map(|(label, cnt)| {
                                                    let is_sel = active_topic.as_deref() == Some(label.as_str());
                                                    let click_label = label.clone();
                                                    view! {
                                                        <button type="button"
                                                            class=if is_sel { "consensus-chip selected" } else { "consensus-chip" }
                                                            on:click=move |_| {
                                                                set_pair_query.update(|q| {
                                                                    if q.topic == click_label {
                                                                        q.topic.clear();
                                                                    } else {
                                                                        q.topic = click_label.clone();
                                                                    }
                                                                    q.page = 1;
                                                                });
                                                                scroll_to_table();
                                                            }>
                                                            <span>{label}</span>
                                                            <b>{cnt}</b>
                                                        </button>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        </div>
                                    </figure>
                                    <figure class="insight-card strong-narrator-card">
                                        <figcaption>{format!("Pasangan kuat (≥ {emb_label}) per perawi · Hadis × Al-Qur'an")}</figcaption>
                                        {{
                                            let list_class = if active_narrator.is_some() {
                                                "strong-narrator-list has-selection"
                                            } else {
                                                "strong-narrator-list"
                                            };
                                            view! { <div class=list_class>
                                        {if summary.strong_narrator_rows.is_empty() {
                                            view! { <p class="loading" style="margin:0;padding:12px 0">"Tidak ada pasangan pada ambang kuat ini."</p> }.into_any()
                                        } else {
                                            summary.strong_narrator_rows.into_iter().map(|(name, strong, strong_lex)| {
                                                let width = strong as f32 / max_strong_n * 100.0;
                                                let share = strong as f32 / total_strong_n * 100.0;
                                                let color = narrator_color(&name);
                                                let is_sel = active_narrator.as_deref() == Some(name.as_str());
                                                let row_cls = if is_sel { "strong-narrator-row selected" } else { "strong-narrator-row" };
                                                let click_name = name.clone();
                                                let tip = format!("{name}: {strong} pasangan ≥ {emb_label} ({share:.1}%) · {strong_lex} TF-IDF ≥ {tfidf_label}");
                                                view! {
                                                    <button type="button"
                                                        class=row_cls
                                                        data-tip=tip.clone() aria-label=tip
                                                        on:click=move |_| {
                                                            set_pair_query.update(|q| {
                                                                if q.narrator == click_name {
                                                                    q.narrator.clear();
                                                                } else {
                                                                    q.narrator = click_name.clone();
                                                                }
                                                                q.page = 1;
                                                            });
                                                        }>
                                                        <span>{name}</span>
                                                        <div class="bar-track">
                                                            <div class="bar-fill" style=format!("width: {width:.1}%; background: {color}")></div>
                                                        </div>
                                                        <b>{format!("{strong} · {share:.1}%")}</b>
                                                    </button>
                                                }
                                            }).collect_view().into_any()
                                        }}
                                        </div> }
                                        }}
                                    </figure>
                                </div>
                            </section>
                            <section class="insight-section" id="analitik" aria-label="Tema dan sebaran ayat">
                                <div class="section-heading"><div><h2>"Tema hadis dan sebaran ayat"</h2></div></div>
                                <NarratorLegend
                                    names=summary.legend_narrators.clone()
                                    active_narrator=active_narrator.clone()
                                    on_select=Some(on_select_narrator)
                                />
                                <div class="insight-grid">
                                    <TopicChart
                                        topics=summary.topic_counts.clone()
                                        focused=selected_topic_index.is_some()
                                        selected=selected_topic_index
                                        active_narrator=active_narrator.clone()
                                        on_select=Some(on_select_topic)
                                    />
                                    <SurahChart
                                        surahs=summary.surah_counts.clone()
                                        active_surah=active_surah.clone()
                                        active_narrator=active_narrator
                                        on_select=Some(on_select_surah)
                                    />
                                </div>
                            </section>
                            <section class="insight-section" id="matriks-topik-surah" aria-label=format!("Matriks {} topik dan {} surah teratas", summary.topic_counts.len(), matrix_surahs.len())>
                                <div class="section-heading">
                                    <div><h2>{format!("Matriks {} topik × {} surah teratas", summary.topic_counts.len(), matrix_surahs.len())}</h2></div>
                                </div>
                                <figure class="insight-card matrix-card">
                                    <div class="matrix-scroll">
                                        <table class="matrix-table topic-surah-matrix">
                                            <thead>
                                                <tr>
                                                    <th>"Topik"</th>
                                                    {matrix_surahs.iter().map(|s| {
                                                        let col_cls = if active_surah.as_deref() == Some(s.as_str()) {
                                                            "selected"
                                                        } else {
                                                            ""
                                                        };
                                                        view! {
                                                            <th scope="col" class=col_cls>{s.clone()}</th>
                                                        }
                                                    }).collect_view()}
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {summary.topic_surah_matrix.into_iter().map(|row| {
                                                    let t_label = row.topic_label;
                                                    let row_sel = active_topic.as_deref() == Some(t_label.as_str());
                                                    let row_cls = if row_sel { "selected" } else { "" };
                                                    view! {
                                                        <tr>
                                                            <th scope="row" class=row_cls>{t_label.clone()}</th>
                                                            {row.counts.into_iter().enumerate().map(|(i, cnt)| {
                                                                let s_name = matrix_surahs[i].clone();
                                                                let col_sel = active_surah.as_deref() == Some(s_name.as_str());
                                                                let cell_cls = if row_sel && col_sel {
                                                                    "matrix-cell ts-cell selected"
                                                                } else if row_sel || col_sel {
                                                                    "matrix-cell ts-cell in-axis"
                                                                } else {
                                                                    "matrix-cell ts-cell"
                                                                };
                                                                let click_topic = t_label.clone();
                                                                let click_surah = s_name.clone();
                                                                let alpha = if cnt == 0 {
                                                                    0.0
                                                                } else {
                                                                    0.08 + (cnt as f32 / max_cell).sqrt() * 0.78
                                                                };
                                                                let bg = if cnt == 0 {
                                                                    "#f5f7f3".to_owned()
                                                                } else {
                                                                    format!("rgba(18, 102, 94, {alpha:.2})")
                                                                };
                                                                let fg = if alpha > 0.54 { "#f7f9f2" } else { "#152e32" };
                                                                let tip = format!("{t_label} × {s_name}\n{cnt} pasangan · Klik untuk filter tabel");
                                                                view! {
                                                                    <td class=cell_cls style=format!("background: {bg}; color: {fg}")>
                                                                        <button type="button" class="matrix-cell-btn" data-tip=tip.clone() aria-label=tip
                                                                            on:click=move |_| {
                                                                                set_pair_query.update(|q| {
                                                                                    if q.topic == click_topic && q.surah == click_surah {
                                                                                        q.topic.clear();
                                                                                        q.surah.clear();
                                                                                    } else {
                                                                                        q.topic = click_topic.clone();
                                                                                        q.surah = click_surah.clone();
                                                                                    }
                                                                                    q.page = 1;
                                                                                });
                                                                                scroll_to_table();
                                                                            }>{cnt}</button>
                                                                    </td>
                                                                }
                                                            }).collect_view()}
                                                        </tr>
                                                    }
                                                }).collect_view()}
                                            </tbody>
                                        </table>
                                    </div>
                                </figure>
                            </section>
                        }.into_any()
                        },
                        Err(error) => view! { <p class="error" role="alert">{format!("Ringkasan gagal dimuat: {error}")}</p> }.into_any(),
                    }
                })}
            </Transition>
            <section class="insight-section" id="tabel" aria-label="Tabel pasangan ayat dan hadis">
                <div class="section-heading">
                    <div><h2>"Tabel pasangan ayat dan hadis"</h2></div>
                </div>
                <PairFilters set_query=set_pair_query initial=Some(initial_pair_query) sync=Some(pair_query) />
                <PairResults query=pair_query set_query=set_pair_query />
            </section>
    }
}
pub(crate) fn encode_query_component(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}
fn parse_min_score(params: &leptos_router::params::ParamsMap) -> f32 {
    params
        .get("min_score")
        .and_then(|value| value.parse::<f32>().ok())
        .filter(|value| value.is_finite())
        .map_or(0.0, |value| value.clamp(0.0, 1.0))
}
pub(crate) fn pair_query_from_params(params: &leptos_router::params::ParamsMap) -> PairQuery {
    PairQuery {
        narrator: params.get("narrator").unwrap_or_default(),
        topic: params.get("topic").unwrap_or_default(),
        surah: params.get("surah").unwrap_or_default(),
        score_method: params.get("score_method").unwrap_or_default(),
        min_score: parse_min_score(params),
        min_embedding: params
            .get("min_embedding")
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|v| v.is_finite())
            .map_or(0.0, |v| v.clamp(0.0, 1.0)),
        min_tfidf: params
            .get("min_tfidf")
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|v| v.is_finite())
            .map_or(0.0, |v| v.clamp(0.0, 1.0)),
        search: params.get("search").unwrap_or_default(),
        ..PairQuery::default()
    }
}
fn topic_href(pair_mode: bool, topic: Option<&str>, narrator: Option<&str>) -> String {
    let mut params = Vec::new();
    if pair_mode {
        params.push("metrik=pasangan".to_owned());
    }
    if let Some(label) = topic.filter(|label| !label.is_empty()) {
        params.push(format!("topik={}", encode_query_component(label)));
    }
    if let Some(name) = narrator.filter(|name| !name.is_empty()) {
        params.push(format!("perawi={}", encode_query_component(name)));
    }
    if params.is_empty() {
        "/topik".to_owned()
    } else {
        format!("/topik?{}", params.join("&"))
    }
}
fn surah_href(
    topic_mode: bool,
    surah: Option<&str>,
    topic: Option<&str>,
    narrator: Option<&str>,
) -> String {
    let mut params = Vec::new();
    if topic_mode {
        params.push("mode=topik".to_owned());
    }
    for (key, value) in [("surah", surah), ("topik", topic), ("perawi", narrator)] {
        if let Some(value) = value.filter(|value| !value.is_empty()) {
            params.push(format!("{key}={}", encode_query_component(value)));
        }
    }
    if params.is_empty() {
        "/surah".to_owned()
    } else {
        format!("/surah?{}", params.join("&"))
    }
}
fn with_score_filter(base: String, filter: &ScoreFilter) -> String {
    let mut params = Vec::new();
    filter.push_params(&mut params);
    if params.is_empty() {
        base
    } else if base.contains('?') {
        format!("{base}&{}", params.join("&"))
    } else {
        format!("{base}?{}", params.join("&"))
    }
}
#[component]
fn ScoreFilterBar(base_path: &'static str) -> impl IntoView {
    let query = leptos_router::hooks::use_query_map();
    let navigate = leptos_router::hooks::use_navigate();
    let initial = ScoreFilter::from_params(&query.get_untracked());
    let initial_min = initial.normalized_min();
    let (draft_method, set_draft_method) = signal(initial.score_method);
    let (draft_min, set_draft_min) = signal(initial_min);
    Effect::new(move |_| {
        let current = ScoreFilter::from_params(&query.get());
        set_draft_min.set(current.normalized_min());
        set_draft_method.set(current.score_method);
    });
    view! {
        <section class="filters filters-global" data-global-filter="true" aria-label="Filter skor">
            <form on:submit=move |ev| {
                ev.prevent_default();
                let current = query.get_untracked();
                let mut params = Vec::new();
                for key in ["metrik", "mode", "surah", "topik", "perawi"] {
                    if let Some(value) = current.get(key).filter(|v| !v.is_empty()) {
                        params.push(format!("{key}={}", encode_query_component(&value)));
                    }
                }
                let next = ScoreFilter {
                    score_method: draft_method.get_untracked(),
                    min_score: draft_min.get_untracked(),
                };
                next.push_params(&mut params);
                let href = if params.is_empty() {
                    base_path.to_owned()
                } else {
                    format!("{base_path}?{}", params.join("&"))
                };
                navigate(
                    &href,
                    leptos_router::NavigateOptions {
                        scroll: false,
                        ..Default::default()
                    },
                );
            }>
                <label>
                    <span>"Metode skor"</span>
                    <select name="score_method" prop:value=move || draft_method.get() on:change:target=move |ev| set_draft_method.set(ev.target().value())>
                        <option value="" selected=move || draft_method.get().is_empty()>"Semua skor"</option>
                        <option value="embedding" selected=move || draft_method.get() == "embedding">"Embedding"</option>
                        <option value="tfidf" selected=move || draft_method.get() == "tfidf">"TF-IDF"</option>
                    </select>
                </label>
                <label class="threshold-filter">
                    <span>"Skor minimum (0–1)"</span>
                    <div class="threshold-control">
                        <input type="range" name="min_score" min="0" max="1" step="0.01"
                            value=format!("{initial_min:.2}")
                            prop:value=move || draft_min.get().to_string()
                            on:input:target=move |ev| {
                                if let Ok(value) = ev.target().value().parse::<f32>() {
                                    set_draft_min.set(value);
                                }
                            } />
                        <output>{move || format!("{:.2}", draft_min.get()).replace('.', ",")}</output>
                    </div>
                </label>
                <button type="submit"><span>"Terapkan filter"</span><b aria-hidden="true">"↗"</b></button>
            </form>
        </section>
    }
}
#[component]
fn TopicPage() -> impl IntoView {
    let query = leptos_router::hooks::use_query_map();
    let score_filter = Memo::new(move |_| ScoreFilter::from_params(&query.get()));
    let breakdown = LocalResource::new(move || get_topic_breakdown(score_filter.get()));
    view! {
        <header class="page-heading">
            <h1>{move || if query.get().get("metrik").as_deref() == Some("pasangan") {
                "Pasangan hadis–ayat per topik"
            } else {
                "Jumlah hadis per topik"
            }}</h1>
        </header>
        <ScoreFilterBar base_path="/topik" />
        <Suspense fallback=|| view! { <p class="loading">"Memuat topik…"</p> }>
            {move || {
                let params = query.get();
                let active_filter = score_filter.get();
                let pair_mode = params.get("metrik").as_deref() == Some("pasangan");
                let raw_topic = params.get("topik").filter(|value| !value.is_empty());
                let raw_narrator = params.get("perawi").filter(|value| !value.is_empty());
                Suspend::new(async move {
                match breakdown.await {
                    Ok(summary) => {
                        let active_narrator = raw_narrator
                            .filter(|name| summary.narrator_counts.iter().any(|item| item.name == *name));
                        let legend_names = summary.legend_narrators.clone();
                        let (selected, topic_label, details_title, details_total, details_unit, details_subtitle, details_narrators) =
                            if pair_mode {
                                let selected = raw_topic.as_deref().and_then(|label| {
                                    summary
                                        .kitab_topic_counts
                                        .iter()
                                        .position(|item| item.label == label)
                                });
                                let item = selected
                                    .and_then(|index| summary.kitab_topic_counts.get(index));
                                let (title, total, subtitle, narrators) = match item {
                                    Some(entry) => (
                                        entry.label.clone(),
                                        entry.pair_count,
                                        format!(
                                            "{:.1}% dari {} pasangan · menurut perawi",
                                            entry.share_pct, summary.pair_count
                                        ),
                                        entry.narrators.clone(),
                                    ),
                                    None => {
                                        let mut totals =
                                            std::collections::BTreeMap::<String, usize>::new();
                                        for entry in &summary.kitab_topic_counts {
                                            for seg in &entry.narrators {
                                                *totals.entry(seg.name.clone()).or_default() +=
                                                    seg.count;
                                            }
                                        }
                                        let narrators: Vec<_> = totals
                                            .into_iter()
                                            .map(|(name, count)| NarratorSegment { name, count })
                                            .collect();
                                        (
                                            "Semua topik".to_owned(),
                                            summary.pair_count,
                                            "Pasangan hadis–ayat menurut perawi".to_owned(),
                                            narrators,
                                        )
                                    }
                                };
                                (
                                    selected,
                                    item.map(|entry| entry.label.clone()),
                                    title,
                                    total,
                                    "pasangan",
                                    subtitle,
                                    narrators,
                                )
                            } else {
                                let selected = raw_topic.as_deref().and_then(|label| {
                                    summary
                                        .topic_counts
                                        .iter()
                                        .position(|item| item.label == label)
                                });
                                let topic = selected
                                    .and_then(|index| summary.topic_counts.get(index));
                                let (title, total, narrators) = match topic {
                                    Some(topic) => (
                                        topic.label.clone(),
                                        topic.hadith_count,
                                        topic.narrators.clone(),
                                    ),
                                    None => {
                                        let mut narrators: Vec<_> = summary
                                            .narrator_counts
                                            .iter()
                                            .map(|item| NarratorSegment {
                                                name: item.name.clone(),
                                                count: item.hadith_count,
                                            })
                                            .collect();
                                        narrators.sort_by(|left, right| left.name.cmp(&right.name));
                                        ("Semua topik".to_owned(), summary.hadith_count, narrators)
                                    }
                                };
                                (
                                    selected,
                                    topic.map(|item| item.label.clone()),
                                    title,
                                    total,
                                    "hadis",
                                    "Hadis unik menurut perawi".to_owned(),
                                    narrators,
                                )
                            };
                        let hadith_mode_href = with_score_filter(
                            topic_href(false, topic_label.as_deref(), active_narrator.as_deref()),
                            &active_filter,
                        );
                        let pair_mode_href = with_score_filter(
                            topic_href(true, topic_label.as_deref(), active_narrator.as_deref()),
                            &active_filter,
                        );
                        let legend_links: Vec<_> = legend_names
                            .iter()
                            .map(|name| {
                                if name == "Lainnya" {
                                    return (name.clone(), String::new(), false);
                                }
                                let is_selected = active_narrator.as_deref() == Some(name.as_str());
                                let href = with_score_filter(
                                    topic_href(
                                        pair_mode,
                                        topic_label.as_deref(),
                                        (!is_selected).then_some(name.as_str()),
                                    ),
                                    &active_filter,
                                );
                                (name.clone(), href, is_selected)
                            })
                            .collect();
                        let aside_hrefs: Vec<_> = details_narrators
                            .iter()
                            .map(|part| {
                                if part.name == "Lainnya" {
                                    return String::new();
                                }
                                let is_selected =
                                    active_narrator.as_deref() == Some(part.name.as_str());
                                with_score_filter(
                                    topic_href(
                                        pair_mode,
                                        topic_label.as_deref(),
                                        (!is_selected).then_some(part.name.as_str()),
                                    ),
                                    &active_filter,
                                )
                            })
                            .collect();
                        view! {
                            <div class="topic-toolbar">
                                <NarratorLegend
                                    names=legend_names
                                    links=Some(legend_links)
                                    active_narrator=active_narrator.clone()
                                />
                                <nav class="metric-toggle" aria-label="Pilih metrik">
                                    <A
                                        scroll=false
                                        href=hadith_mode_href
                                        attr:class=if !pair_mode { "selected" } else { "" }
                                        attr:aria-current=(!pair_mode).then_some("true")
                                    >"Hadis unik"</A>
                                    <A
                                        scroll=false
                                        href=pair_mode_href
                                        attr:class=if pair_mode { "selected" } else { "" }
                                        attr:aria-current=pair_mode.then_some("true")
                                    >"Pasangan"</A>
                                </nav>
                            </div>
                            <div class="topic-focus-layout">
                                {if pair_mode {
                                    view! {
                                        <KitabTopicChart
                                            items=summary.kitab_topic_counts
                                            focused=true
                                            selected=selected
                                            active_narrator=active_narrator.clone()
                                            score_filter=Some(active_filter.clone())
                                        />
                                    }.into_any()
                                } else {
                                    view! {
                                        <TopicChart
                                            topics=summary.topic_counts
                                            focused=true
                                            selected=selected
                                            active_narrator=active_narrator.clone()
                                            score_filter=Some(active_filter.clone())
                                        />
                                    }.into_any()
                                }}
                                <BreakdownAside
                                    pair_mode=pair_mode
                                    title=details_title
                                    total=details_total
                                    unit=details_unit
                                    subtitle=details_subtitle
                                    narrators=details_narrators
                                    narrator_hrefs=Some(aside_hrefs)
                                    topic_label=topic_label.clone()
                                    active_narrator=active_narrator.clone()
                                />
                            </div>
                        }.into_any()
                    }
                    Err(error) => view! { <p class="error" role="alert">{format!("Topik gagal dimuat: {error}")}</p> }.into_any(),
                }
                })
            }}
        </Suspense>
        {move || {
            let params = query.get();
            view! {
                <TopicPairs
                    topic=params.get("topik").filter(|v| !v.is_empty())
                    narrator=params.get("perawi").filter(|v| !v.is_empty())
                    score_method=params.get("score_method").filter(|v| !v.is_empty())
                    min_score=parse_min_score(&params)
                />
            }
        }}
    }
}
#[derive(Clone)]
struct SurahRowItem {
    surah: String,
    topic: Option<String>,
    label: String,
    label_lower: String,
    pair_count: usize,
    ayah_stats: Option<(usize, usize)>,
    narrators: Vec<NarratorSegment>,
    base_href: String,
}
#[component]
fn SurahPage() -> impl IntoView {
    let query = leptos_router::hooks::use_query_map();
    let score_filter = Memo::new(move |_| ScoreFilter::from_params(&query.get()));
    let active_narrator = Memo::new(move |_| query.get().get("perawi").filter(|v| !v.is_empty()));
    let active_surah = Memo::new(move |_| query.get().get("surah").filter(|v| !v.is_empty()));
    let active_topic = Memo::new(move |_| {
        let params = query.get();
        (params.get("mode").as_deref() == Some("topik"))
            .then(|| params.get("topik").filter(|v| !v.is_empty()))
            .flatten()
    });
    let breakdown = LocalResource::new(move || get_surah_breakdown(score_filter.get()));
    let (filter_text, set_filter_text) = signal(String::new());
    view! {
        <header class="page-heading">
            <h1>{move || if query.get().get("mode").as_deref() == Some("topik") {
                "Keterkaitan surah dengan topik hadis"
            } else {
                "Ayat berpasangan per surah"
            }}</h1>
        </header>
        <ScoreFilterBar base_path="/surah" />
        <Suspense fallback=|| view! { <p class="loading">"Memuat surah…"</p> }>
            {move || {
                let params = query.get();
                let active_filter = score_filter.get();
                let mode = params.get("mode").as_deref() == Some("topik");
                let raw_narrator = params.get("perawi").filter(|v| !v.is_empty());
                let raw_surah = params.get("surah").filter(|v| !v.is_empty());
                let raw_topic = mode
                    .then(|| params.get("topik").filter(|v| !v.is_empty()))
                    .flatten();
                Suspend::new(async move {
                match breakdown.await {
                    Ok(b) => {
                        let narrator = raw_narrator.filter(|name| name != "Lainnya");
                        let surah = raw_surah
                            .filter(|name| b.surah_counts.iter().any(|item| item.name == *name));
                        let topic = raw_topic.filter(|label| {
                            b.surah_topic_counts.iter().any(|item| {
                                surah.as_deref().is_none_or(|s| item.surah_name == s)
                                    && item.topic_label == *label
                            })
                        });
                        let surah_mode_href = with_score_filter(
                            surah_href(false, surah.as_deref(), None, narrator.as_deref()),
                            &active_filter,
                        );
                        let topic_mode_href = with_score_filter(
                            surah_href(
                                true,
                                surah.as_deref(),
                                topic.as_deref(),
                                narrator.as_deref(),
                            ),
                            &active_filter,
                        );
                        let legend_links: Vec<_> = b
                            .narrators
                            .iter()
                            .map(|name| {
                                if name == "Lainnya" {
                                    return (name.clone(), String::new(), false);
                                }
                                let is_selected = narrator.as_deref() == Some(name.as_str());
                                let href = with_score_filter(
                                    surah_href(
                                        mode,
                                        surah.as_deref(),
                                        topic.as_deref(),
                                        (!is_selected).then_some(name.as_str()),
                                    ),
                                    &active_filter,
                                );
                                (name.clone(), href, is_selected)
                            })
                            .collect();
                        let list_items = if mode {
                            b.surah_topic_counts
                                .iter()
                                .map(|item| {
                                    let label =
                                        format!("{} · {}", item.surah_name, item.topic_label);
                                    SurahRowItem {
                                        surah: item.surah_name.clone(),
                                        topic: Some(item.topic_label.clone()),
                                        label_lower: label.to_lowercase(),
                                        label,
                                        pair_count: item.pair_count,
                                        ayah_stats: None,
                                        narrators: item.narrators.clone(),
                                        base_href: with_score_filter(
                                            surah_href(
                                                true,
                                                Some(&item.surah_name),
                                                Some(&item.topic_label),
                                                None,
                                            ),
                                            &active_filter,
                                        ),
                                    }
                                })
                                .collect::<Vec<_>>()
                        } else {
                            b.surah_counts
                                .iter()
                                .map(|item| SurahRowItem {
                                    surah: item.name.clone(),
                                    topic: None,
                                    label: item.name.clone(),
                                    label_lower: item.name.to_lowercase(),
                                    pair_count: item.pair_count,
                                    ayah_stats: Some((item.strong_ayah_count, item.ayah_count)),
                                    narrators: item.narrators.clone(),
                                    base_href: with_score_filter(
                                        surah_href(false, Some(&item.name), None, None),
                                        &active_filter,
                                    ),
                                })
                                .collect::<Vec<_>>()
                        };
                        let total_all = b.pair_count;
                        let (details_title, details_total, details_subtitle, details_narrators) =
                            if mode {
                                let exact = surah.as_deref().zip(topic.as_deref()).and_then(
                                    |(s, t)| {
                                        b.surah_topic_counts.iter().find(|item| {
                                            item.surah_name == s && item.topic_label == t
                                        })
                                    },
                                );
                                if let Some(entry) = exact {
                                    let share = entry.pair_count as f32
                                        / total_all.max(1) as f32
                                        * 100.0;
                                    (
                                        format!("{} · {}", entry.surah_name, entry.topic_label),
                                        entry.pair_count,
                                        format!("{share:.1}% dari {total_all} pasangan · menurut perawi"),
                                        entry.narrators.clone(),
                                    )
                                } else {
                                    let mut totals =
                                        std::collections::BTreeMap::<String, usize>::new();
                                    let mut total_pairs = 0_usize;
                                    for item in b.surah_topic_counts.iter().filter(|item| {
                                        surah.as_deref().is_none_or(|s| item.surah_name == s)
                                            && topic.as_deref().is_none_or(|t| item.topic_label == t)
                                    }) {
                                        total_pairs += item.pair_count;
                                        for seg in &item.narrators {
                                            *totals.entry(seg.name.clone()).or_default() +=
                                                seg.count;
                                        }
                                    }
                                    let narrators = totals
                                        .into_iter()
                                        .map(|(name, count)| NarratorSegment { name, count })
                                        .collect::<Vec<_>>();
                                    let title = match (&surah, &topic) {
                                        (Some(s), None) => format!("{s} · Semua topik"),
                                        (None, Some(t)) => format!("Semua surah · {t}"),
                                        _ => "Semua surah & topik".to_owned(),
                                    };
                                    (
                                        title,
                                        total_pairs,
                                        "Pasangan hadis–ayat menurut perawi".to_owned(),
                                        narrators,
                                    )
                                }
                            } else if let Some(entry) = surah.as_deref().and_then(|s| {
                                b.surah_counts.iter().find(|item| item.name == s)
                            }) {
                                let share = entry.pair_count as f32
                                    / total_all.max(1) as f32
                                    * 100.0;
                                let ayah_pct = entry.strong_ayah_count as f32
                                    / entry.ayah_count.max(1) as f32
                                    * 100.0;
                                (
                                    entry.name.clone(),
                                    entry.pair_count,
                                    format!(
                                        "{share:.1}% dari {total_all} pasangan · {}/{} ayat ≥0,80 ({ayah_pct:.1}%)",
                                        entry.strong_ayah_count, entry.ayah_count
                                    ),
                                    entry.narrators.clone(),
                                )
                            } else {
                                let mut totals =
                                    std::collections::BTreeMap::<String, usize>::new();
                                let mut total_ayahs = 0_usize;
                                let mut strong_ayahs = 0_usize;
                                for item in &b.surah_counts {
                                    total_ayahs += item.ayah_count;
                                    strong_ayahs += item.strong_ayah_count;
                                    for seg in &item.narrators {
                                        *totals.entry(seg.name.clone()).or_default() += seg.count;
                                    }
                                }
                                let narrators = totals
                                    .into_iter()
                                    .map(|(name, count)| NarratorSegment { name, count })
                                    .collect::<Vec<_>>();
                                let ayah_pct = strong_ayahs as f32
                                    / total_ayahs.max(1) as f32
                                    * 100.0;
                                (
                                    "Semua surah".to_owned(),
                                    total_all,
                                    format!(
                                        "{strong_ayahs}/{total_ayahs} ayat ≥0,80 ({ayah_pct:.1}%) · menurut perawi"
                                    ),
                                    narrators,
                                )
                            };
                        let aside_hrefs: Vec<_> = details_narrators
                            .iter()
                            .map(|part| {
                                if part.name == "Lainnya" {
                                    return String::new();
                                }
                                let is_selected =
                                    narrator.as_deref() == Some(part.name.as_str());
                                with_score_filter(
                                    surah_href(
                                        mode,
                                        surah.as_deref(),
                                        topic.as_deref(),
                                        (!is_selected).then_some(part.name.as_str()),
                                    ),
                                    &active_filter,
                                )
                            })
                            .collect();
                        let (list_title, unit_label, placeholder) = if mode {
                            (
                                "Keterkaitan surah dengan topik hadis",
                                "kombinasi",
                                "Cari surah atau topik…",
                            )
                        } else {
                            ("Ayat berpasangan per surah", "surah", "Cari surah…")
                        };
                        view! {
                            <div class="topic-toolbar">
                                <NarratorLegend
                                    names=b.narrators
                                    links=Some(legend_links)
                                    active_narrator=narrator.clone()
                                />
                                <nav class="metric-toggle" aria-label="Pilih tampilan">
                                    <A
                                        scroll=false
                                        href=surah_mode_href
                                        attr:class=if !mode { "selected" } else { "" }
                                        attr:aria-current=(!mode).then_some("true")
                                    >"Per surah"</A>
                                    <A
                                        scroll=false
                                        href=topic_mode_href
                                        attr:class=if mode { "selected" } else { "" }
                                        attr:aria-current=mode.then_some("true")
                                    >"Surah × topik"</A>
                                </nav>
                            </div>
                            <div class="topic-focus-layout">
                                <SurahListCard
                                    topic_mode=mode
                                    title=list_title
                                    unit_label=unit_label
                                    placeholder=placeholder
                                    items=list_items
                                    filter_text=filter_text
                                    set_filter_text=set_filter_text
                                    active_surah=active_surah
                                    active_topic=active_topic
                                    active_narrator=active_narrator
                                    active_filter=score_filter
                                />
                                <BreakdownAside
                                    title=details_title
                                    total=details_total
                                    unit="pasangan"
                                    subtitle=details_subtitle
                                    narrators=details_narrators
                                    narrator_hrefs=Some(aside_hrefs)
                                    topic_label=topic
                                    active_narrator=narrator
                                />
                            </div>
                        }.into_any()
                    }
                    Err(error) => {
                        view! { <p class="error" role="alert">{format!("Surah gagal dimuat: {error}")}</p> }.into_any()
                    }
                }
                })
            }}
        </Suspense>
        {move || {
            let params = query.get();
            let topic = (params.get("mode").as_deref() == Some("topik"))
                .then(|| params.get("topik").filter(|v| !v.is_empty()))
                .flatten();
            view! {
                <TopicPairs
                    surah=params.get("surah").filter(|v| !v.is_empty())
                    topic=topic
                    narrator=params.get("perawi").filter(|v| !v.is_empty())
                    score_method=params.get("score_method").filter(|v| !v.is_empty())
                    min_score=parse_min_score(&params)
                />
            }
        }}
    }
}
#[component]
fn SurahListCard(
    topic_mode: bool,
    title: &'static str,
    unit_label: &'static str,
    placeholder: &'static str,
    items: Vec<SurahRowItem>,
    filter_text: ReadSignal<String>,
    set_filter_text: WriteSignal<String>,
    active_surah: Memo<Option<String>>,
    active_topic: Memo<Option<String>>,
    active_narrator: Memo<Option<String>>,
    active_filter: Memo<ScoreFilter>,
) -> impl IntoView {
    let max_count = items
        .iter()
        .map(|item| item.pair_count)
        .max()
        .unwrap_or(1)
        .max(1) as f32;
    let total_items = items.len();
    let filter_lower = Memo::new(move |_| filter_text.get().trim().to_lowercase());
    let search_haystacks = StoredValue::new(
        items
            .iter()
            .map(|item| item.label_lower.clone())
            .collect::<Vec<_>>(),
    );
    let count_text = move || {
        let q = filter_lower.get();
        if q.is_empty() {
            format!("{total_items} {unit_label}")
        } else {
            let visible = search_haystacks
                .with_value(|labels| labels.iter().filter(|l| l.contains(&q)).count());
            format!("{visible} / {total_items}")
        }
    };
    let navigate = leptos_router::hooks::use_navigate();
    let chart_class = move || {
        let base = if topic_mode {
            "insight-card surah-topic-chart"
        } else {
            "insight-card surah-chart"
        };
        if active_surah.get().is_some() || (topic_mode && active_topic.get().is_some()) {
            format!("{base} is-focused")
        } else {
            base.to_owned()
        }
    };
    let row_base = if topic_mode {
        "surah-topic-row"
    } else {
        "surah-row"
    };
    let on_list_click = move |ev: leptos::ev::MouseEvent| {
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::JsCast;
            if ev.meta_key() || ev.ctrl_key() || ev.shift_key() || ev.button() != 0 {
                return;
            }
            let Some(target) = ev
                .target()
                .and_then(|t| t.dyn_into::<leptos::web_sys::Element>().ok())
            else {
                return;
            };
            let Ok(Some(anchor)) = target.closest("a") else {
                return;
            };
            let Ok(Some(row)) = anchor.closest("[data-surah]") else {
                return;
            };
            let Some(row_surah) = row.get_attribute("data-surah") else {
                return;
            };
            let row_topic = row.get_attribute("data-topic");
            let cur_surah = active_surah.get_untracked();
            let cur_topic = active_topic.get_untracked();
            let cur_narrator = active_narrator.get_untracked();
            let cur_filter = active_filter.get_untracked();
            let row_selected = cur_surah.as_deref() == Some(row_surah.as_str())
                && (!topic_mode || cur_topic.as_deref() == row_topic.as_deref());
            ev.prevent_default();
            if let Some(seg_narrator) = anchor.get_attribute("data-narrator") {
                let next_narrator =
                    if row_selected && cur_narrator.as_deref() == Some(seg_narrator.as_str()) {
                        None
                    } else {
                        Some(seg_narrator.as_str())
                    };
                let href = with_score_filter(
                    surah_href(
                        topic_mode,
                        Some(&row_surah),
                        row_topic.as_deref(),
                        next_narrator,
                    ),
                    &cur_filter,
                );
                navigate(&href, Default::default());
            } else {
                let href = if row_selected {
                    with_score_filter(
                        surah_href(topic_mode, None, None, cur_narrator.as_deref()),
                        &cur_filter,
                    )
                } else {
                    with_score_filter(
                        surah_href(
                            topic_mode,
                            Some(&row_surah),
                            row_topic.as_deref(),
                            cur_narrator.as_deref(),
                        ),
                        &cur_filter,
                    )
                };
                navigate(&href, Default::default());
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (&ev, &navigate, &active_filter);
        }
    };
    view! {
        <figure class=chart_class>
            <figcaption>{title}</figcaption>
            <div class="list-filter-bar">
                <input
                    type="search"
                    placeholder=placeholder
                    aria-label=placeholder
                    prop:value=move || filter_text.get()
                    on:input:target=move |ev| set_filter_text.set(ev.target().value())
                />
                <span class="list-filter-count">{count_text}</span>
            </div>
            <div
                class="surah-list-scroll"
                data-active-narrator=move || active_narrator.get()
                on:click=on_list_click
            >
                {
                    let seg_filter = active_filter.get_untracked();
                    items.into_iter().map(|item| {
                    let width = item.pair_count as f32 / max_count * 100.0;
                    let total_narrators = item
                        .narrators
                        .iter()
                        .map(|n| n.count)
                        .sum::<usize>()
                        .max(1) as f32;
                    let count_text = match item.ayah_stats {
                        Some((strong, total)) => {
                            format!("{} · {strong}/{total} ≥0,80", item.pair_count)
                        }
                        None => item.pair_count.to_string(),
                    };
                    let label_title = match item.ayah_stats {
                        Some((strong, total)) => {
                            let pct = strong as f32 / total.max(1) as f32 * 100.0;
                            format!(
                                "{}\n{} pasangan · {strong}/{total} ayat ≥0,80 ({pct:.1}%)\n{}",
                                item.label,
                                item.pair_count,
                                narrator_summary(&item.narrators, "pasangan")
                            )
                        }
                        None => format!(
                            "{}\n{}",
                            item.label,
                            narrator_summary(&item.narrators, "pasangan")
                        ),
                    };
                    let row_surah = item.surah.clone();
                    let row_topic = item.topic.clone();
                    let row_surah_sel = item.surah.clone();
                    let row_topic_sel = item.topic.clone();
                    let label_lower = item.label_lower;
                    let is_selected = Memo::new(move |_| {
                        active_surah.get().as_deref() == Some(row_surah_sel.as_str())
                            && (!topic_mode
                                || active_topic.get().as_deref() == row_topic_sel.as_deref())
                    });
                    let row_class = move || {
                        if is_selected.get() {
                            format!("{row_base} selected")
                        } else {
                            row_base.to_owned()
                        }
                    };
                    let seg_surah = item.surah;
                    let seg_topic = item.topic;
                    let count_aria = label_title.clone();
                    view! {
                        <div
                            class=row_class
                            data-surah=row_surah
                            data-topic=row_topic
                            data-selected=move || is_selected.get().then_some("true")
                            hidden=move || {
                                let q = filter_lower.get();
                                !q.is_empty() && !label_lower.contains(&q)
                            }
                        >
                            <a
                                href=item.base_href.clone()
                                class="topic-row-label"
                                data-noscroll="true"
                                aria-current=move || is_selected.get().then_some("true")
                                title=label_title.clone()
                            >{item.label}</a>
                            <div class="bar-track narrator-stack" role="img" aria-label=label_title>
                                <div class="bar-fill" style=format!("width: {width:.1}%")>
                                    {item.narrators.into_iter().map(|seg| {
                                        let share = seg.count as f32 / total_narrators * 100.0;
                                        let color = narrator_color(&seg.name);
                                        let seg_name = seg.name;
                                        if seg_name == "Lainnya" {
                                            let span_title = format!(
                                                "{}: {} pasangan ({share:.1}%)",
                                                seg_name, seg.count
                                            );
                                            view! {
                                                <span
                                                    class="bar-segment"
                                                    style=format!("width: {share:.2}%; background: {color}")
                                                    data-tip=span_title
                                                ></span>
                                            }.into_any()
                                        } else {
                                            let seg_href = with_score_filter(
                                                surah_href(
                                                    topic_mode,
                                                    Some(&seg_surah),
                                                    seg_topic.as_deref(),
                                                    Some(&seg_name),
                                                ),
                                                &seg_filter,
                                            );
                                            let seg_title = format!(
                                                "{}: {} pasangan ({share:.1}%) · Filter & {}",
                                                seg_name, seg.count, seg_name
                                            );
                                            view! {
                                                <a
                                                    href=seg_href
                                                    class="bar-segment"
                                                    data-noscroll="true"
                                                    data-narrator=seg_name
                                                    style=format!("width: {share:.2}%; background: {color}")
                                                    data-tip=seg_title.clone()
                                                    aria-label=seg_title
                                                ></a>
                                            }.into_any()
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                            <a
                                href=item.base_href
                                class="topic-row-count"
                                data-noscroll="true"
                                aria-label=count_aria.clone()
                                title=count_aria
                            >{count_text}</a>
                        </div>
                    }
                }).collect_view()}
            </div>
        </figure>
    }
}
#[component]
fn BreakdownAside(
    #[prop(optional)] pair_mode: bool,
    title: String,
    total: usize,
    unit: &'static str,
    subtitle: String,
    narrators: Vec<NarratorSegment>,
    #[prop(default = None)] topic_label: Option<String>,
    #[prop(default = None)] active_narrator: Option<String>,
    #[prop(default = None)] narrator_hrefs: Option<Vec<String>>,
    #[prop(default = None)] aside_percent_total: Option<usize>,
) -> impl IntoView {
    let details_class = if active_narrator.is_some() {
        "insight-card topic-details has-selection"
    } else {
        "insight-card topic-details"
    };
    let denom = aside_percent_total.unwrap_or(total).max(1) as f32;
    view! {
        <aside class=details_class data-topic=topic_label.clone()>
            <h2>{title}</h2>
            <strong>{format!("{total} {unit}")}</strong>
            <p>{subtitle}</p>
            {narrators.into_iter().enumerate().map(|(index, part)| {
                let percent = part.count as f32 / denom * 100.0;
                let is_selected = active_narrator.as_deref() == Some(part.name.as_str());
                let next_narrator = (!is_selected).then_some(part.name.as_str());
                let href = narrator_hrefs
                    .as_ref()
                    .and_then(|hrefs| hrefs.get(index).cloned())
                    .unwrap_or_else(|| {
                        if part.name == "Lainnya" {
                            String::new()
                        } else {
                            topic_href(pair_mode, topic_label.as_deref(), next_narrator)
                        }
                    });
                let row_class = if is_selected { "topic-narrator selected" } else { "topic-narrator" };
                let color = narrator_color(&part.name);
                let link_title = if is_selected {
                    "Tampilkan semua perawi".to_owned()
                } else {
                    format!("Filter tabel ke {}", part.name)
                };
                if href.is_empty() {
                    view! {
                        <div class="topic-narrator">
                            <i style=format!("background: {color}")></i>
                            <span>{part.name}</span>
                            <b>{format!("{} · {:.1}%", part.count, percent)}</b>
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <A
                            scroll=false
                            href=href
                            attr:class=row_class
                            attr:aria-current=is_selected.then_some("true")
                            attr:title=link_title
                        >
                            <i style=format!("background: {color}")></i>
                            <span>{part.name}</span>
                            <b>{format!("{} · {:.1}%", part.count, percent)}</b>
                        </A>
                    }.into_any()
                }
            }).collect_view()}
        </aside>
    }
}
#[component]
fn TopicPairs(
    #[prop(default = None)] surah: Option<String>,
    #[prop(default = None)] topic: Option<String>,
    #[prop(default = None)] narrator: Option<String>,
    #[prop(default = None)] score_method: Option<String>,
    #[prop(default = 0.0)] min_score: f32,
) -> impl IntoView {
    let mut eyebrow = match (surah.as_deref(), topic.as_deref(), narrator.as_deref()) {
        (Some(s), Some(t), Some(n)) => format!("Surah · {s} · {t} · {n}"),
        (Some(s), Some(t), None) => format!("Surah · {s} · {t}"),
        (Some(s), None, Some(n)) => format!("Surah · {s} · {n}"),
        (Some(s), None, None) => format!("Surah · {s}"),
        (None, Some(t), Some(n)) => format!("Topik · {t} · {n}"),
        (None, Some(t), None) => format!("Topik · {t}"),
        (None, None, Some(n)) => format!("Semua data · {n}"),
        (None, None, None) => "Semua data".to_owned(),
    };
    let default_method = score_method.unwrap_or_default();
    let default_min = if min_score.is_finite() {
        min_score.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if default_min > 0.0 {
        let method_label = match default_method.as_str() {
            "embedding" => "Embedding",
            "tfidf" => "TF-IDF",
            _ => "Semua skor",
        };
        eyebrow.push_str(&format!(
            " · {method_label} ≥ {}",
            format!("{default_min:.2}").replace('.', ",")
        ));
    }
    let surah_scope = surah.clone();
    let topic_scope = topic.clone();
    let narrator_scope = narrator.clone();
    let score_method_scope = (!default_method.is_empty()).then(|| default_method.clone());
    let min_score_scope = (default_min > 0.0).then(|| format!("{default_min:.2}"));
    let (query, set_query) = signal(PairQuery {
        surah: surah.unwrap_or_default(),
        topic: topic.unwrap_or_default(),
        narrator: narrator.unwrap_or_default(),
        score_method: default_method,
        min_score: default_min,
        page: 1,
        page_size: 50,
        ..PairQuery::default()
    });
    view! {
        <PairResults
            query=query
            set_query=set_query
            eyebrow=Some(eyebrow)
            surah_scope=surah_scope
            topic_scope=topic_scope
            narrator_scope=narrator_scope
            score_method_scope=score_method_scope
            min_score_scope=min_score_scope
        />
    }
}
#[component]
fn PairResults(
    query: ReadSignal<PairQuery>,
    set_query: WriteSignal<PairQuery>,
    #[prop(default = None)] eyebrow: Option<String>,
    #[prop(default = None)] surah_scope: Option<String>,
    #[prop(default = None)] topic_scope: Option<String>,
    #[prop(default = None)] narrator_scope: Option<String>,
    #[prop(default = None)] score_method_scope: Option<String>,
    #[prop(default = None)] min_score_scope: Option<String>,
) -> impl IntoView {
    let pairs = LocalResource::new(move || get_pair_page(query.get()));
    let eyebrow = eyebrow.unwrap_or_else(|| "Indeks korespondensi".to_owned());
    view! {
            <Transition fallback=|| view! { <p class="loading">"Memuat pasangan…"</p> }>
                {move || {
                    let eyebrow = eyebrow.clone();
                    let surah_scope = surah_scope.clone();
                    let topic_scope = topic_scope.clone();
                    let narrator_scope = narrator_scope.clone();
                    let score_method_scope = score_method_scope.clone();
                    let min_score_scope = min_score_scope.clone();
                    let q_snap = query.get_untracked();
                    let min_emb_attr = (q_snap.min_embedding > 0.0).then(|| format!("{:.2}", q_snap.min_embedding));
                    let min_tfidf_attr = (q_snap.min_tfidf > 0.0).then(|| format!("{:.2}", q_snap.min_tfidf));
                    Suspend::new(async move {
                    match pairs.await {
                        Ok(page) => {
                            let shown_start = if page.total_rows == 0 { 0 } else { (page.page - 1) * page.page_size + 1 };
                            let shown_end = (shown_start + page.rows.len()).saturating_sub(1);
                            let previous = page.page > 1;
                            let next = page.page < page.total_pages;
                            view! {
                                <section class="results" aria-label="Hasil pasangan ayat dan hadis" id="hasil"
                                    data-surah=surah_scope data-topic=topic_scope data-narrator=narrator_scope
                                    data-score-method=score_method_scope data-min-score=min_score_scope
                                    data-min-embedding=min_emb_attr data-min-tfidf=min_tfidf_attr>
                                    <div class="results-heading">
                                        <div class="results-title"><span>{eyebrow}</span><h2>"Pasangan yang ditemukan"</h2><p>{format!("{shown_start}–{shown_end} dari {} pasangan · Pilih satu baris untuk membuka teks", page.total_rows)}</p></div>
                                        <nav class="pagination" aria-label="Navigasi halaman">
                                            <button type="button" disabled= !previous on:click=move |_| set_query.update(|value| value.page = value.page.saturating_sub(1))>"Sebelumnya"</button>
                                            <span>{format!("Halaman {} dari {}", page.page, page.total_pages)}</span>
                                            <button type="button" disabled= !next on:click=move |_| set_query.update(|value| value.page = value.page.saturating_add(1))>"Berikutnya"</button>
                                        </nav>
                                    </div>
                                    <div class="table-scroll">
                                        <table class="pair-table">
                                            <thead>
                                                <tr>
                                                    {[
                                                        (Column::Hadith, "Hadis"),
                                                        (Column::Ayah, "Ayat"),
                                                        (Column::Narrator, "Perawi"),
                                                        (Column::Topic, "Topik"),
                                                        (Column::Embedding, "Embedding"),
                                                        (Column::Tfidf, "TF-IDF"),
                                                        (Column::EmbeddingExcess, "Ekses E"),
                                                        (Column::TfidfExcess, "Ekses TF"),
                                                    ].into_iter().map(|(column,label)| {
                                                        let direction = move || query.get().sort_by.filter(|(c,_)| *c == column).map(|(_,d)| d);
                                                        view! {
                                                            <th scope="col" aria-sort=move || match direction() {
                                                                Some(Direction::Desc) => "descending", Some(Direction::Asc) => "ascending", None => "none"
                                                            }>
                                                                <button type="button" class="sort-button" on:click=move |_| set_query.update(|q| q.cycle(column))>
                                                                    {label}
                                                                    <span aria-hidden="true">{move || match direction() {
                                                                        Some(Direction::Desc) => "↓", Some(Direction::Asc) => "↑", None => "↕"
                                                                    }}</span>
                                                                </button>
                                                            </th>
                                                        }
                                                    }).collect_view()}
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {page.rows.into_iter().map(pair_rows).collect_view()}
                                            </tbody>
                                        </table>
                                    </div>
                                    <div class="pagination bottom-pagination">
                                        <button type="button" disabled= !previous on:click=move |_| set_query.update(|value| value.page = value.page.saturating_sub(1))>"Sebelumnya"</button>
                                        <span>{format!("Halaman {} dari {}", page.page, page.total_pages)}</span>
                                        <button type="button" disabled= !next on:click=move |_| set_query.update(|value| value.page = value.page.saturating_add(1))>"Berikutnya"</button>
                                    </div>
                                </section>
                            }.into_any()
                        },
                        Err(error) => view! { <p class="error" role="alert">{format!("Pasangan gagal dimuat: {error}")}</p> }.into_any(),
                    }
                    })
                }}
            </Transition>
    }
}
fn jumlah(n: usize) -> String {
    let mut value = n.to_string();
    for i in (1..value.len()).rev().skip(2).step_by(3) {
        value.insert(i, '.');
    }
    value
}

#[component]
fn Histogram(
    title: &'static str,
    bins: Vec<usize>,
    threshold: RwSignal<usize>,
    #[prop(default = None)] on_commit: Option<Callback<usize>>,
) -> impl IntoView {
    let peak = bins.iter().copied().max().unwrap_or(1).max(1);
    let total = bins.iter().sum::<usize>().max(1);
    let bars = bins
        .iter()
        .enumerate()
        .map(|(i, &count)| {
            let label = format!("Skor {}% · {} pasangan", i, jumlah(count));
            let height = count as f64 / peak as f64 * 100.;
            view! {
                <button type="button" title=label.clone() aria-label=label
                    class:passed=move || { i >= threshold.get() }
                    on:click=move |_| {
                        threshold.set(i);
                        if let Some(cb) = on_commit {
                            cb.run(i);
                        }
                    }>
                    <i style=format!("height:{height}%;min-height:{}px",usize::from(count>0)*2)></i>
                </button>
            }
        })
        .collect_view();
    view! {
        <figure class="score-card">
            <figcaption>
                <span>{title}</span>
                <label class="score-range">"Skor minimum"
                    <input type="range" min="0" max="100" step="1"
                        value=threshold.get_untracked().to_string()
                        prop:value=move || threshold.get().to_string()
                        on:input:target=move |ev| {
                            if let Ok(v) = ev.target().value().parse::<usize>() {
                                threshold.set(v.min(100));
                            }
                        }
                        on:change:target=move |ev| {
                            if let Ok(v) = ev.target().value().parse::<usize>() {
                                let clamped = v.min(100);
                                threshold.set(clamped);
                                if let Some(cb) = on_commit {
                                    cb.run(clamped);
                                }
                            }
                        } />
                    <output>{move || format!("{:.2}", threshold.get() as f32 / 100.).replace('.', ",")}</output>
                </label>
            </figcaption>
            <div class="score-count">{move || {
                let count = bins[threshold.get()..].iter().sum::<usize>();
                let share = format!("{:.2}%",count as f64 * 100. / total as f64).replace('.',",");
                view! { <strong>{jumlah(count)}</strong>" pasangan lolos "<b>{share}</b> }
            }}</div>
            <div class="score-bars">
                {bars}
                <span style:left=move || format!("{}%",threshold.get() as f64 * 100./101.)></span>
            </div>
            <div class="score-axis"><span>"0"</span><span>"0,25"</span><span>"0,50"</span><span>"0,75"</span><span>"1"</span></div>
        </figure>
    }
}
fn narrator_color(name: &str) -> &'static str {
    match name {
        "Abu Hurairah" => "#0072b2",
        "Aisyah" => "#d08100",
        "Anas bin Malik" => "#008f72",
        "Ibnu Abbas" => "#a64d91",
        "Ibnu Umar" => "#c44e1a",
        "Abdullah" => "#3d7a80",
        "Lainnya" => "#8b9a92",
        _ => "#586c72",
    }
}

fn narrator_summary(items: &[NarratorSegment], unit: &str) -> String {
    let total = items.iter().map(|item| item.count).sum::<usize>().max(1) as f32;
    items
        .iter()
        .map(|item| {
            let pct = item.count as f32 / total * 100.0;
            format!("{}: {} {unit} ({pct:.1}%)", item.name, item.count)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[component]
fn NarratorBar(
    narrators: Vec<NarratorSegment>,
    width: f32,
    unit: &'static str,
    #[prop(default = None)] active_narrator: Option<String>,
    #[prop(optional)] pair_mode: bool,
    #[prop(default = None)] topic_label: Option<String>,
    #[prop(optional)] topic_selected: bool,
    #[prop(default = None)] segment_links: Option<Vec<(String, bool)>>,
    #[prop(default = None)] score_filter: Option<ScoreFilter>,
    #[prop(default = None)] on_select_narrator: Option<Callback<String>>,
) -> impl IntoView {
    let total = narrators
        .iter()
        .map(|item| item.count)
        .sum::<usize>()
        .max(1) as f32;
    let label = narrator_summary(&narrators, unit);
    view! {
        <div class="bar-track narrator-stack" role="img" aria-label=label>
            <div class="bar-fill" style=format!("width: {width:.1}%")>
                {narrators.into_iter().enumerate().map(|(seg_index, item)| {
                    let share = item.count as f32 / total * 100.0;
                    let is_active_narrator = active_narrator.as_deref() == Some(item.name.as_str());
                    let dimmed = active_narrator.as_deref().is_some_and(|name| name != item.name);
                    let color = narrator_color(&item.name);
                    if let Some(cb) = on_select_narrator.filter(|_| item.name != "Lainnya") {
                        let name_for_click = item.name.clone();
                        let tip = format!("{}: {} {unit} ({share:.1}%) · Klik untuk filter tabel", item.name, item.count);
                        let aria_label = tip.clone();
                        let segment_class = if topic_selected && is_active_narrator {
                            "bar-segment selected"
                        } else if dimmed {
                            "bar-segment is-dimmed"
                        } else {
                            "bar-segment"
                        };
                        return view! {
                            <button
                                type="button"
                                class=segment_class
                                style=format!("width: {share:.2}%; background: {color}")
                                data-tip=tip
                                aria-label=aria_label
                                on:click=move |_| cb.run(name_for_click.clone())
                            ></button>
                        }.into_any();
                    }
                    let interactive = segment_links
                        .as_ref()
                        .and_then(|links| links.get(seg_index).cloned())
                        .or_else(|| {
                            topic_label.as_deref().filter(|_| item.name != "Lainnya").map(|label| {
                                let is_selected_segment = topic_selected && is_active_narrator;
                                let base = if is_selected_segment {
                                    topic_href(pair_mode, Some(label), None)
                                } else {
                                    topic_href(pair_mode, Some(label), Some(item.name.as_str()))
                                };
                                let href = match &score_filter {
                                    Some(filter) => with_score_filter(base, filter),
                                    None => base,
                                };
                                (href, is_selected_segment)
                            })
                        });
                    if let Some((href, is_selected_segment)) = interactive {
                        let segment_class = if is_selected_segment {
                            "bar-segment selected"
                        } else if dimmed {
                            "bar-segment is-dimmed"
                        } else {
                            "bar-segment"
                        };
                        let title = if is_selected_segment {
                            format!("{}: {} {unit} ({share:.1}%) · Tampilkan semua perawi", item.name, item.count)
                        } else {
                            format!("{}: {} {unit} ({share:.1}%) · Filter & {}", item.name, item.count, item.name)
                        };
                        let aria_label = title.clone();
                        view! {
                            <a
                                href=href
                                class=segment_class
                                data-noscroll="true"
                                style=format!("width: {share:.2}%; background: {color}")
                                data-tip=title
                                aria-label=aria_label
                                aria-current=is_selected_segment.then_some("true")
                            ></a>
                        }.into_any()
                    } else {
                        let title = format!("{}: {} {unit} ({share:.1}%)", item.name, item.count);
                        let segment_class = if dimmed {
                            "bar-segment is-dimmed"
                        } else {
                            "bar-segment"
                        };
                        view! {
                            <span class=segment_class style=format!("width: {share:.2}%; background: {color}")
                                data-tip=title></span>
                        }.into_any()
                    }
                }).collect_view()}
            </div>
        </div>
    }
}

#[component]
fn NarratorLegend(
    names: Vec<String>,
    #[prop(optional)] interactive: bool,
    #[prop(optional)] pair_mode: bool,
    #[prop(default = None)] selected_topic: Option<String>,
    #[prop(default = None)] active_narrator: Option<String>,
    #[prop(default = None)] links: Option<Vec<(String, String, bool)>>,
    #[prop(default = None)] on_select: Option<Callback<String>>,
) -> impl IntoView {
    let legend_class = if active_narrator.is_some() {
        "narrator-legend has-selection"
    } else {
        "narrator-legend"
    };
    view! {
        <div class=legend_class aria-label="Perawi">
            <span>"Perawi"</span>
            {if let Some(cb) = on_select {
                names.into_iter().map(|name| {
                    let color = narrator_color(&name);
                    if name == "Lainnya" {
                        return view! {
                            <span class="narrator-key"><i style=format!("background: {color}")></i>{name}</span>
                        }.into_any();
                    }
                    let is_selected = active_narrator.as_deref() == Some(name.as_str());
                    let key_class = if is_selected { "narrator-key selected" } else { "narrator-key" };
                    let title = if is_selected {
                        "Tampilkan semua perawi".to_owned()
                    } else {
                        format!("Filter ke {name}")
                    };
                    let click_name = name.clone();
                    view! {
                        <button
                            type="button"
                            class=key_class
                            aria-pressed=is_selected.to_string()
                            title=title
                            on:click=move |_| cb.run(click_name.clone())
                        >
                            <i style=format!("background: {color}")></i>{name}
                        </button>
                    }.into_any()
                }).collect_view().into_any()
            } else if let Some(links) = links {
                links.into_iter().map(|(name, href, is_selected)| {
                    let color = narrator_color(&name);
                    if href.is_empty() {
                        return view! {
                            <span class="narrator-key"><i style=format!("background: {color}")></i>{name}</span>
                        }.into_any();
                    }
                    let key_class = if is_selected { "narrator-key selected" } else { "narrator-key" };
                    let title = if is_selected {
                        "Tampilkan semua perawi".to_owned()
                    } else {
                        format!("Filter tabel ke {name}")
                    };
                    view! {
                        <A
                            scroll=false
                            href=href
                            attr:class=key_class
                            attr:aria-current=is_selected.then_some("true")
                            attr:title=title
                        >
                            <i style=format!("background: {color}")></i>{name}
                        </A>
                    }.into_any()
                }).collect_view().into_any()
            } else {
                names.into_iter().map(|name| {
                    let color = narrator_color(&name);
                    if interactive {
                        let is_selected = active_narrator.as_deref() == Some(name.as_str());
                        let href = topic_href(pair_mode, selected_topic.as_deref(), (!is_selected).then_some(name.as_str()));
                        let key_class = if is_selected { "narrator-key selected" } else { "narrator-key" };
                        let title = if is_selected {
                            "Tampilkan semua perawi".to_owned()
                        } else {
                            format!("Filter tabel ke {name}")
                        };
                        view! {
                            <A
                                scroll=false
                                href=href
                                attr:class=key_class
                                attr:aria-current=is_selected.then_some("true")
                                attr:title=title
                            >
                                <i style=format!("background: {color}")></i>{name}
                            </A>
                        }.into_any()
                    } else {
                        view! {
                            <span class="narrator-key"><i style=format!("background: {color}")></i>{name}</span>
                        }.into_any()
                    }
                }).collect_view().into_any()
            }}
        </div>
    }
}

#[component]
fn TopicChart(
    topics: Vec<TopicCount>,
    focused: bool,
    selected: Option<usize>,
    #[prop(default = None)] active_narrator: Option<String>,
    #[prop(default = None)] score_filter: Option<ScoreFilter>,
    #[prop(default = None)] on_select: Option<Callback<(String, Option<String>)>>,
) -> impl IntoView {
    let max_count = topics
        .iter()
        .map(|item| item.hadith_count)
        .max()
        .unwrap_or(1)
        .max(1) as f32;
    let chart_class = if focused && selected.is_some() {
        "insight-card topic-chart is-focused"
    } else {
        "insight-card topic-chart"
    };
    view! {
        <figure class=chart_class>
            <figcaption>
                {if focused || on_select.is_some() {
                    view! { "Jumlah hadis per topik" }.into_any()
                } else {
                    view! { <A href="/topik">"Jumlah hadis per topik ↗"</A> }.into_any()
                }}
            </figcaption>
            {topics.into_iter().enumerate().map(|(index, item)| {
                let width = (item.hadith_count as f32 / max_count * 100.0).round();
                let is_selected = focused && selected == Some(index);
                let title = if on_select.is_some() {
                    format!("Filter tabel ke topik {}\n{}", item.label, narrator_summary(&item.narrators, "hadis"))
                } else if is_selected {
                    format!("Batalkan pilihan {}\n{}", item.label, narrator_summary(&item.narrators, "hadis"))
                } else {
                    format!("Buka topik {}\n{}", item.label, narrator_summary(&item.narrators, "hadis"))
                };
                if let Some(cb) = on_select {
                    let topic_for_label = item.label.clone();
                    let topic_for_seg = item.label.clone();
                    let topic_for_count = item.label.clone();
                    let seg_cb = Callback::new(move |n: String| cb.run((topic_for_seg.clone(), Some(n))));
                    let label_title = title.clone();
                    return view! {
                        <div class=if is_selected { "topic-bar-row selected" } else { "topic-bar-row" }
                            data-selected=is_selected.then_some("true")>
                            <button type="button" class="topic-row-label" title=label_title
                                on:click=move |_| cb.run((topic_for_label.clone(), None))>
                                {item.label}
                            </button>
                            <NarratorBar
                                narrators=item.narrators
                                width=width
                                unit="hadis"
                                active_narrator=active_narrator.clone()
                                topic_selected=is_selected
                                on_select_narrator=Some(seg_cb)
                            />
                            <button type="button" class="topic-row-count" title=title
                                on:click=move |_| cb.run((topic_for_count.clone(), None))>
                                {item.hadith_count}
                            </button>
                        </div>
                    }.into_any();
                }
                let row_narrator = if focused { active_narrator.clone() } else { None };
                let next_topic = if focused && is_selected { None } else { Some(item.label.as_str()) };
                let href = match &score_filter {
                    Some(filter) => with_score_filter(
                        topic_href(false, next_topic, row_narrator.as_deref()),
                        filter,
                    ),
                    None => topic_href(false, next_topic, row_narrator.as_deref()),
                };
                if focused {
                    let bar_topic = item.label.clone();
                    let label_href = href.clone();
                    let label_title = title.clone();
                    let count_aria = title.clone();
                    view! {
                        <div class=if is_selected { "topic-bar-row selected" } else { "topic-bar-row" }
                            data-selected=is_selected.then_some("true")>
                            <A scroll=false href=label_href
                                attr:class="topic-row-label"
                                attr:aria-current=is_selected.then_some("true")
                                attr:title=label_title>
                                {item.label}
                            </A>
                            <NarratorBar
                                narrators=item.narrators
                                width=width
                                unit="hadis"
                                active_narrator=row_narrator
                                topic_label=Some(bar_topic)
                                topic_selected=is_selected
                                score_filter=score_filter.clone()
                            />
                            <A scroll=false href=href
                                attr:class="topic-row-count"
                                attr:aria-label=count_aria
                                attr:title=title>
                                {item.hadith_count}
                            </A>
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <A href=href
                            attr:class="topic-bar-row"
                            attr:title=title>
                            <span>{item.label}</span>
                            <NarratorBar
                                narrators=item.narrators
                                width=width
                                unit="hadis"
                            />
                            <b>{item.hadith_count}</b>
                        </A>
                    }.into_any()
                }
            }).collect_view()}
        </figure>
    }
}
#[component]
fn KitabTopicChart(
    items: Vec<KitabTopicCount>,
    focused: bool,
    selected: Option<usize>,
    #[prop(default = None)] active_narrator: Option<String>,
    #[prop(default = None)] score_filter: Option<ScoreFilter>,
) -> impl IntoView {
    let max_share = items
        .iter()
        .map(|item| item.share_pct)
        .fold(0.0_f32, f32::max)
        .max(f32::EPSILON);
    let chart_class = if focused && selected.is_some() {
        "insight-card kitab-topic-chart is-focused"
    } else {
        "insight-card kitab-topic-chart"
    };
    view! {
        <figure class=chart_class>
            <figcaption>
                {if focused {
                    view! { "Pasangan hadis–ayat per topik" }.into_any()
                } else {
                    view! { <A href="/topik?metrik=pasangan">"Pasangan hadis–ayat per topik ↗"</A> }.into_any()
                }}
            </figcaption>
            {items.into_iter().enumerate().map(|(index, item)| {
                let width = item.share_pct / max_share * 100.0;
                let is_selected = focused && selected == Some(index);
                let title = if is_selected {
                    format!("Batalkan pilihan {}\n{}", item.label, narrator_summary(&item.narrators, "pasangan"))
                } else {
                    format!("Buka topik {}\n{}", item.label, narrator_summary(&item.narrators, "pasangan"))
                };
                let row_narrator = if focused { active_narrator.clone() } else { None };
                let next_topic = if focused && is_selected { None } else { Some(item.label.as_str()) };
                let href = match &score_filter {
                    Some(filter) => with_score_filter(
                        topic_href(true, next_topic, row_narrator.as_deref()),
                        filter,
                    ),
                    None => topic_href(true, next_topic, row_narrator.as_deref()),
                };
                let metric = format!("{} · {:.1}%", item.pair_count, item.share_pct);
                if focused {
                    let bar_topic = item.label.clone();
                    let label_href = href.clone();
                    let label_title = title.clone();
                    let count_aria = title.clone();
                    view! {
                        <div class=if is_selected { "kitab-topic-row selected" } else { "kitab-topic-row" }
                            data-selected=is_selected.then_some("true")>
                            <A scroll=false href=label_href
                                attr:class="topic-row-label"
                                attr:aria-current=is_selected.then_some("true")
                                attr:title=label_title>
                                {item.label}
                            </A>
                            <NarratorBar
                                narrators=item.narrators
                                width=width
                                unit="pasangan"
                                active_narrator=row_narrator
                                pair_mode=true
                                topic_label=Some(bar_topic)
                                topic_selected=is_selected
                                score_filter=score_filter.clone()
                            />
                            <A scroll=false href=href
                                attr:class="topic-row-count"
                                attr:aria-label=count_aria
                                attr:title=title>
                                {metric}
                            </A>
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <A href=href attr:class="kitab-topic-row" attr:title=title>
                            <span>{item.label}</span>
                            <NarratorBar narrators=item.narrators width=width unit="pasangan" />
                            <b>{metric}</b>
                        </A>
                    }.into_any()
                }
            }).collect_view()}
        </figure>
    }
}
#[component]
fn SurahChart(
    surahs: Vec<SurahCount>,
    #[prop(default = None)] active_surah: Option<String>,
    #[prop(default = None)] active_narrator: Option<String>,
    #[prop(default = None)] on_select: Option<Callback<(String, Option<String>)>>,
) -> impl IntoView {
    let max_count = surahs
        .iter()
        .map(|item| item.pair_count)
        .max()
        .unwrap_or(1)
        .max(1) as f32;
    let total_surahs = surahs.len();
    let (surah_filter, set_surah_filter) = signal(String::new());
    let filter_lower = Memo::new(move |_| surah_filter.get().trim().to_ascii_lowercase());
    let names_lower = StoredValue::new(
        surahs
            .iter()
            .map(|item| item.name.to_ascii_lowercase())
            .collect::<Vec<_>>(),
    );
    let show_search = on_select.is_some() || total_surahs > 12;
    let chart_class = if active_surah.is_some() {
        "insight-card surah-chart is-focused"
    } else {
        "insight-card surah-chart"
    };
    let rows_view = surahs
        .into_iter()
        .map(|item| {
            let name_lower = item.name.to_ascii_lowercase();
            let is_hidden = move || {
                let q = filter_lower.get();
                !q.is_empty() && !name_lower.contains(&q)
            };
            let is_selected = active_surah.as_deref() == Some(item.name.as_str());
            let width = item.pair_count as f32 / max_count * 100.0;
            let ayah_pct = item.strong_ayah_count as f32 / item.ayah_count.max(1) as f32 * 100.0;
            let metric = format!(
                "{} · {}/{} ≥0,80",
                item.pair_count, item.strong_ayah_count, item.ayah_count
            );
            let title = format!(
                "Filter tabel ke {}\n{} pasangan · {}/{} ayat ≥0,80 ({ayah_pct:.1}%)\n{}",
                item.name,
                item.pair_count,
                item.strong_ayah_count,
                item.ayah_count,
                narrator_summary(&item.narrators, "pasangan")
            );
            if let Some(cb) = on_select {
                let surah_for_label = item.name.clone();
                let surah_for_seg = item.name.clone();
                let surah_for_count = item.name.clone();
                let seg_cb =
                    Callback::new(move |n: String| cb.run((surah_for_seg.clone(), Some(n))));
                let label_title = title.clone();
                return view! {
                    <div class=if is_selected { "surah-row selected" } else { "surah-row" }
                        data-selected=is_selected.then_some("true")
                        hidden=is_hidden>
                        <button type="button" class="topic-row-label" title=label_title
                            on:click=move |_| cb.run((surah_for_label.clone(), None))>
                            {item.name}
                        </button>
                        <NarratorBar
                            narrators=item.narrators
                            width=width
                            unit="pasangan"
                            active_narrator=active_narrator.clone()
                            topic_selected=is_selected
                            on_select_narrator=Some(seg_cb)
                        />
                        <button type="button" class="topic-row-count" title=title
                            on:click=move |_| cb.run((surah_for_count.clone(), None))>
                            {metric}
                        </button>
                    </div>
                }
                .into_any();
            }
            let href = surah_href(false, Some(&item.name), None, None);
            view! {
                <A href=href attr:class="surah-row" attr:title=title attr:hidden=is_hidden>
                    <span>{item.name}</span>
                    <NarratorBar narrators=item.narrators width=width unit="pasangan" />
                    <b>{metric}</b>
                </A>
            }
            .into_any()
        })
        .collect_view();
    view! {
        <figure class=chart_class>
            <figcaption>
                {if on_select.is_some() {
                    view! { "Ayat berpasangan terbanyak menurut surah" }.into_any()
                } else {
                    view! { <A href="/surah">"Ayat berpasangan terbanyak menurut surah ↗"</A> }.into_any()
                }}
            </figcaption>
            {show_search.then(|| view! {
                <div class="list-filter-bar">
                    <input
                        type="search"
                        placeholder="Cari nama surah…"
                        aria-label="Cari nama surah"
                        prop:value=move || surah_filter.get()
                        on:input:target=move |ev| set_surah_filter.set(ev.target().value())
                    />
                    <span class="list-filter-count">
                        {move || {
                            let q = filter_lower.get();
                            if q.is_empty() {
                                format!("{total_surahs} surah")
                            } else {
                                let visible = names_lower.with_value(|list| {
                                    list.iter().filter(|name| name.contains(&q)).count()
                                });
                                format!("{visible} / {total_surahs} surah")
                            }
                        }}
                    </span>
                </div>
            })}
            <div class="surah-list-scroll">{rows_view}</div>
        </figure>
    }
}
fn pair_rows(row: PairRow) -> impl IntoView {
    view! {
        <tr class="pair">
            <td><button type="button" class="row-toggle" aria-expanded="false">
                <span aria-hidden="true">"›"</span>
                {format!("Hadis {}", row.hadith_id)}
            </button></td>
            <td>{format!("{} · {}", row.ayah_reference, row.surah_name)}</td>
            <td>{row.narrator.clone()}</td>
            <td>{row.topic_label.clone()}</td>
            <td class="score">{format!("{:.4}", row.embedding_similarity)}</td>
            <td class="score">{format!("{:.4}", row.tfidf_similarity)}</td>
            <td class="score">{format!("{:+.4}", row.embedding_excess)}</td>
            <td class="score">{format!("{:+.4}", row.tfidf_excess)}</td>
        </tr>
        <tr class="detail-row" hidden><td colspan="8">
            <div class="reading">
                <section><span class="reading-label">"Teks hadis · Shahih Al-Bukhari"</span><strong>"Matan hadis"</strong>
                    <p>{row.hadith_matn}</p>
                    {(!row.hadith_arabic.is_empty()).then(|| view! {
                        <p class="arabic" lang="ar" dir="rtl">{row.hadith_arabic}</p>
                    })}
                    <p class="detail-label">{format!("{} · Topik {} · {}", row.narrator, row.topic_id, row.topic_label)}</p>
                    <a class="graph-link" href=format!("/graf?hadis={}",row.hadith_id) target="_blank" rel="noopener"
                        aria-label=format!("Buka graf hadis {} di tab baru",row.hadith_id)>"Lihat hadis ini di graf ↗"</a>
                </section>
                <section><span class="reading-label">"Rujukan Al-Qur’an"</span><strong>{format!("{} · {}", row.ayah_reference, row.surah_name)}</strong>
                    <p>{format!("Surah {} · Ayat {}", row.surah_number, row.ayah_number)}</p>
                    <p class="arabic" lang="ar" dir="rtl">{row.quran_arabic}</p>
                    <p>{row.ayah_translation}</p>
                    <a class="graph-link" href=format!("/graf?ayat={}",row.ayah_reference) target="_blank" rel="noopener"
                        aria-label=format!("Buka graf ayat {} di tab baru",row.ayah_reference)>"Lihat ayat ini di graf ↗"</a>
                </section>
            </div>
        </td></tr>
    }
}

#[component]
fn PairFilters(
    set_query: WriteSignal<PairQuery>,
    #[prop(default = None)] initial: Option<PairQuery>,
    #[prop(default = None)] sync: Option<ReadSignal<PairQuery>>,
) -> impl IntoView {
    let clamp_unit = |value: f32| {
        if value.is_finite() {
            value.clamp(0.0, 1.0)
        } else {
            0.0
        }
    };
    let initial = initial.unwrap_or_default();
    let default_emb = clamp_unit(initial.min_embedding);
    let default_tfidf = clamp_unit(initial.min_tfidf);
    let (search, set_search) = signal(initial.search);
    let (narrator, set_narrator) = signal(initial.narrator);
    let (topic, set_topic) = signal(initial.topic);
    let (surah, set_surah) = signal(initial.surah);
    let (min_embedding, set_min_embedding) = signal(default_emb);
    let (min_tfidf, set_min_tfidf) = signal(default_tfidf);
    if let Some(sync) = sync {
        Effect::new(move |_| {
            let q = sync.get();
            set_search.set(q.search);
            set_narrator.set(q.narrator);
            set_topic.set(q.topic);
            set_surah.set(q.surah);
            set_min_embedding.set(clamp_unit(q.min_embedding));
            set_min_tfidf.set(clamp_unit(q.min_tfidf));
        });
    }
    let commit_filters = move || {
        let next_narrator = narrator.get_untracked();
        let next_search = search.get_untracked();
        let next_topic = topic.get_untracked();
        let next_surah = surah.get_untracked();
        let next_min_emb = min_embedding.get_untracked();
        let next_min_tfidf = min_tfidf.get_untracked();
        set_query.update(|value| {
            value.narrator = next_narrator;
            value.search = next_search;
            value.topic = next_topic;
            value.surah = next_surah;
            value.score_method.clear();
            value.min_score = 0.0;
            value.min_embedding = next_min_emb;
            value.min_tfidf = next_min_tfidf;
            value.page = 1;
        });
    };
    let reset_filters = move |_| {
        set_search.set(String::new());
        set_narrator.set(String::new());
        set_topic.set(String::new());
        set_surah.set(String::new());
        set_min_embedding.set(0.0);
        set_min_tfidf.set(0.0);
        set_query.set(PairQuery {
            page: 1,
            page_size: 50,
            ..PairQuery::default()
        });
    };
    let has_active_filter = move || {
        let local = !narrator.get().is_empty()
            || !topic.get().is_empty()
            || !surah.get().is_empty()
            || !search.get().is_empty()
            || min_embedding.get() > 0.0
            || min_tfidf.get() > 0.0;
        let synced = sync.is_some_and(|s| {
            let q = s.get();
            q.hadith_id.is_some()
                || q.ayah_reference.is_some()
                || !q.narrator.is_empty()
                || !q.topic.is_empty()
                || !q.surah.is_empty()
                || !q.search.is_empty()
                || !q.score_method.is_empty()
                || q.min_score > 0.0
                || q.min_embedding > 0.0
                || q.min_tfidf > 0.0
                || q.sort_by.is_some()
        });
        local || synced
    };
    let summary = LocalResource::new(get_dashboard_summary);
    view! {
        <Suspense fallback=|| view! { <p class="loading">"Memuat pilihan filter…"</p> }>
            {move || Suspend::new(async move {
                match summary.await {
                    Ok(summary) => view! {
                        <section class="filters filters-pairs" aria-label="Filter pasangan" id="pencarian" data-live-filter="true">
                            <div class="filter-intro"><strong>"Filter"</strong></div>
                                <form on:submit=move |ev| {
                                    ev.prevent_default();
                                    commit_filters();
                                }>
                                    <div class="filter-row-selects">
                                        <label class="narrator-filter">
                                            <span>"Perawi"</span>
                                            <select name="narrator" prop:value=move || narrator.get() on:change:target=move |ev| {
                                                set_narrator.set(ev.target().value());
                                                commit_filters();
                                            }>
                                                <option value="">"Semua perawi"</option>
                                                {summary.narrator_counts.iter().map(|item| {
                                                    let name = item.name.clone();
                                                    let option_value = name.clone();
                                                    let match_value = name.clone();
                                                    view! { <option value=option_value selected=move || narrator.get() == match_value>{name}</option> }
                                                }).collect_view()}
                                            </select>
                                        </label>
                                        <label>
                                            <span>"Topik/tema"</span>
                                            <select name="topic" prop:value=move || topic.get() on:change:target=move |ev| {
                                                set_topic.set(ev.target().value());
                                                commit_filters();
                                            }>
                                                <option value="">"Semua topik"</option>
                                                {summary.topic_counts.iter().map(|item| {
                                                    let label = item.label.clone();
                                                    let option_value = label.clone();
                                                    let match_value = label.clone();
                                                    view! { <option value=option_value selected=move || topic.get() == match_value>{label}</option> }
                                                }).collect_view()}
                                            </select>
                                        </label>
                                        <label>
                                            <span>"Surah Al-Qur’an"</span>
                                            <select name="surah" prop:value=move || surah.get() on:change:target=move |ev| {
                                                set_surah.set(ev.target().value());
                                                commit_filters();
                                            }>
                                                <option value="">"Semua surah"</option>
                                                {summary.surah_filter_options.iter().map(|name| {
                                                    let name = name.clone();
                                                    let option_value = name.clone();
                                                    let match_value = name.clone();
                                                    view! { <option value=option_value selected=move || surah.get() == match_value>{name}</option> }
                                                }).collect_view()}
                                            </select>
                                        </label>
                                    </div>
                                    <div class="filter-row-controls">
                                        <div class="score-stack">
                                            <label class="threshold-filter">
                                                <span>"Skor Embedding (0–1)"</span>
                                                <div class="threshold-control">
                                                    <input type="range" name="min_embedding" min="0" max="1" step="0.01"
                                                        value=format!("{default_emb:.2}")
                                                        prop:value=move || format!("{:.2}", min_embedding.get())
                                                        on:input:target=move |ev| {
                                                            if let Ok(value) = ev.target().value().parse::<f32>() {
                                                                set_min_embedding.set(clamp_unit(value));
                                                            }
                                                        }
                                                        on:change:target=move |ev| {
                                                            if let Ok(value) = ev.target().value().parse::<f32>() {
                                                                set_min_embedding.set(clamp_unit(value));
                                                                commit_filters();
                                                            }
                                                        } />
                                                    <output>{move || format!("{:.2}", min_embedding.get()).replace('.', ",")}</output>
                                                </div>
                                            </label>
                                            <label class="threshold-filter">
                                                <span>"Skor TF-IDF (0–1)"</span>
                                                <div class="threshold-control">
                                                    <input type="range" name="min_tfidf" min="0" max="1" step="0.01"
                                                        value=format!("{default_tfidf:.2}")
                                                        prop:value=move || format!("{:.2}", min_tfidf.get())
                                                        on:input:target=move |ev| {
                                                            if let Ok(value) = ev.target().value().parse::<f32>() {
                                                                set_min_tfidf.set(clamp_unit(value));
                                                            }
                                                        }
                                                        on:change:target=move |ev| {
                                                            if let Ok(value) = ev.target().value().parse::<f32>() {
                                                                set_min_tfidf.set(clamp_unit(value));
                                                                commit_filters();
                                                            }
                                                        } />
                                                    <output>{move || format!("{:.2}", min_tfidf.get()).replace('.', ",")}</output>
                                                </div>
                                            </label>
                                        </div>
                                        <div class="filter-action-stack">
                                            <label class="search-field">
                                                <span>"Kata kunci"</span>
                                                <input type="search" prop:value=move || search.get()
                                                    placeholder="Cari ID, teks hadis, nomor ayat, atau terjemahan"
                                                    on:input:target=move |ev| {
                                                        set_search.set(ev.target().value());
                                                        commit_filters();
                                                    } />
                                            </label>
                                            <div class="filter-reset-row">
                                                <button type="button" class="reset-filter-btn" disabled=move || !has_active_filter() on:click=reset_filters>
                                                    <span>"Reset filter"</span><b aria-hidden="true">"↺"</b>
                                                </button>
                                            </div>
                                        </div>
                                    </div>
                                </form>
                        </section>
                    }.into_any(),
                    Err(error) => view! { <p class="error" role="alert">{format!("Pilihan filter gagal dimuat: {error}")}</p> }.into_any(),
                }
            })}
        </Suspense>
    }
}
