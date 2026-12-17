use crate::{hadith::get_hadith_dashboard_summary, PairFilters, PairQuery};
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

type GraphQuery = PairQuery;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct HadithGraphQuery {
    pub hadith_id: Option<String>,
    pub narrator: String,
    pub topic: String,
    pub search: String,
    pub min_score: f32,
}

#[derive(Serialize, Deserialize)]
pub struct Node {
    pub reference: String,
    pub hadith: bool,
    pub label: String,
}

#[derive(Serialize, Deserialize)]
pub struct GraphData {
    pub nodes: Vec<Node>,
    /// Flat node index pairs `[h0, a0, h1, a1, ...]`.
    pub edges: Vec<u32>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct NodeLink {
    pub hadith: bool,
    pub reference: String,
    pub label: String,
    pub text: String,
    pub embedding: f32,
    pub tfidf: f32,
    #[serde(default)]
    pub subtitle: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct NodeDetail {
    pub label: String,
    pub text: String,
    #[serde(default)]
    pub arabic: String,
    pub links: Vec<NodeLink>,
}

async fn get_graph(query: GraphQuery) -> Result<GraphData, String> {
    crate::quran_store::query_graph(query).await
}

async fn get_graph_node(
    query: GraphQuery,
    hadith: bool,
    reference: String,
) -> Result<NodeDetail, String> {
    crate::quran_store::query_graph_node(query, hadith, reference).await
}

async fn get_hadith_graph(query: HadithGraphQuery) -> Result<GraphData, String> {
    crate::hadith_store::query_graph(query).await
}

async fn get_hadith_graph_node(
    query: HadithGraphQuery,
    reference: String,
) -> Result<NodeDetail, String> {
    crate::hadith_store::query_graph_node(query, reference).await
}

#[derive(Clone)]
enum GraphMode {
    Bipartite(GraphQuery),
    HadithOnly(HadithGraphQuery),
}

#[component]
pub fn GraphPage() -> impl IntoView {
    let params = leptos_router::hooks::use_query_map().get_untracked();
    let initial_query = crate::pair_query_from_params(&params);
    let (query, set_query) = signal(initial_query.clone());
    // Fetch once in the browser so the full graph isn't duplicated in SSR HTML.
    let graph = LocalResource::new(move || {
        let filters = query.get();
        async move {
            let detail_query = filters.clone();
            get_graph(filters)
                .await
                .map(|data| (GraphMode::Bipartite(detail_query), Arc::new(data)))
                .map_err(|e| e.to_string())
        }
    });
    view! {
        <header class="page-heading"><h1>"Graf hubungan hadis dan ayat"</h1></header>
        <PairFilters set_query=set_query initial=Some(initial_query) />
        <Suspense fallback=|| view! { <p class="loading">"Memuat graf…"</p> }>
            {move || graph.get().map(|result| match result {
                Err(error) => view! { <p class="error" role="alert">{format!("Graf gagal dimuat. {error}")}</p> }.into_any(),
                Ok((_, data)) if data.edges.is_empty() => view! { <p class="loading">"Tidak ada pasangan yang cocok. Ubah filter atau turunkan skor minimum."</p> }.into_any(),
                Ok((mode, data)) => view! { <Network data=data mode=mode /> }.into_any(),
            })}
        </Suspense>
    }
}

fn hadith_graph_query_from_params(params: &leptos_router::params::ParamsMap) -> HadithGraphQuery {
    let hadith_id = params.get("hadis").filter(|s| !s.trim().is_empty());
    let default_min = if hadith_id.is_some() { 0.80 } else { 0.90 };
    let min_score = params
        .get("min_score")
        .and_then(|v| v.parse::<f32>().ok())
        .filter(|v| v.is_finite())
        .map_or(default_min, |v| v.clamp(0.80, 1.0));
    HadithGraphQuery {
        hadith_id,
        narrator: params.get("narrator").unwrap_or_default(),
        topic: params.get("topic").unwrap_or_default(),
        search: params.get("search").unwrap_or_default(),
        min_score,
    }
}

#[component]
pub fn HadithGraphPage() -> impl IntoView {
    let params = leptos_router::hooks::use_query_map().get_untracked();
    let initial_query = hadith_graph_query_from_params(&params);
    let (query, set_query) = signal(initial_query.clone());
    let graph = LocalResource::new(move || {
        let filters = query.get();
        async move {
            let detail_query = filters.clone();
            get_hadith_graph(filters)
                .await
                .map(|data| (GraphMode::HadithOnly(detail_query), Arc::new(data)))
                .map_err(|e| e.to_string())
        }
    });
    view! {
        <header class="page-heading"><h1>"Graf hubungan antar-hadis"</h1></header>
        <HadithGraphFilters set_query=set_query initial=initial_query />
        <Suspense fallback=|| view! { <p class="loading">"Memuat graf hadis…"</p> }>
            {move || graph.get().map(|result| match result {
                Err(error) => view! { <p class="error" role="alert">{format!("Graf hadis gagal dimuat. {error}")}</p> }.into_any(),
                Ok((_, data)) if data.edges.is_empty() => view! { <p class="loading">"Tidak ada pasangan hadis yang cocok. Ubah filter atau turunkan skor minimum."</p> }.into_any(),
                Ok((mode, data)) => view! { <Network data=data mode=mode /> }.into_any(),
            })}
        </Suspense>
    }
}

#[component]
fn HadithGraphFilters(
    set_query: WriteSignal<HadithGraphQuery>,
    initial: HadithGraphQuery,
) -> impl IntoView {
    let default_min = if initial.min_score.is_finite() {
        initial.min_score.clamp(0.80, 1.0)
    } else {
        0.90
    };
    let hadith_id = initial.hadith_id.clone();
    let (narrator, set_narrator) = signal(initial.narrator);
    let (topic, set_topic) = signal(initial.topic);
    let (search, set_search) = signal(initial.search);
    let (score_text, set_score_text) = signal(format!("{default_min:.2}"));
    let summary = LocalResource::new(get_hadith_dashboard_summary);

    view! {
        <Suspense fallback=|| view! { <p class="loading">"Memuat pilihan filter…"</p> }>
            {move || Suspend::new({
                let hadith_id = hadith_id.clone();
                async move {
                    match summary.await {
                        Ok(data) => view! {
                            <section class="filters filters-hadith" aria-label="Filter graf hadis" id="pencarian-hadis" data-hadith-filter="true">
                                <div class="filter-intro"><strong>"Filter"</strong></div>
                                <form on:submit={
                                    let hadith_id = hadith_id.clone();
                                    move |ev| {
                                        ev.prevent_default();
                                        let parsed = score_text
                                            .get()
                                            .trim()
                                            .replace(',', ".")
                                            .parse::<f32>()
                                            .ok()
                                            .filter(|v| v.is_finite())
                                            .map_or(default_min, |v| v.clamp(0.80, 1.0));
                                        set_score_text.set(format!("{parsed:.2}"));
                                        set_query.set(HadithGraphQuery {
                                            hadith_id: hadith_id.clone(),
                                            narrator: narrator.get(),
                                            topic: topic.get(),
                                            search: search.get(),
                                            min_score: parsed,
                                        });
                                    }
                                }>
                                    <label>
                                        <span>"Perawi"</span>
                                        <select prop:value=move || narrator.get() on:change:target=move |ev| set_narrator.set(ev.target().value())>
                                            <option value="">"Semua perawi"</option>
                                            {data.all_narrators.into_iter().map(|n| {
                                                let v = n.name.clone();
                                                view! { <option value=v>{n.name}</option> }
                                            }).collect_view()}
                                        </select>
                                    </label>
                                    <label>
                                        <span>"Topik"</span>
                                        <select prop:value=move || topic.get() on:change:target=move |ev| set_topic.set(ev.target().value())>
                                            <option value="">"Semua topik"</option>
                                            {data.topics.into_iter().map(|t| {
                                                let v = t.label.clone();
                                                view! { <option value=v>{t.label}</option> }
                                            }).collect_view()}
                                        </select>
                                    </label>
                                    <label class="score-number-filter">
                                        <span>"Skor BERT (0,80–1,00)"</span>
                                        <input type="number" min="0.80" max="1.00" step="0.01"
                                            prop:value=move || score_text.get()
                                            on:input:target=move |ev| set_score_text.set(ev.target().value()) />
                                    </label>
                                    <label class="search-field-wide">
                                        <span>"Kata kunci"</span>
                                        <input type="search" prop:value=move || search.get()
                                            placeholder="Cari ID hadis, perawi, topik, atau matn"
                                            on:input:target=move |ev| set_search.set(ev.target().value()) />
                                    </label>
                                    <button type="submit"><span>"Terapkan filter"</span><b aria-hidden="true">"↗"</b></button>
                                </form>
                            </section>
                        }.into_any(),
                        Err(error) => view! { <p class="error" role="alert">{format!("Filter graf hadis gagal dimuat: {error}")}</p> }.into_any(),
                    }
                }
            })}
        </Suspense>
    }
}

#[derive(Clone)]
enum DetailState {
    Idle,
    Loading,
    Ready(NodeDetail),
    Error(String),
}

#[component]
fn Network(data: Arc<GraphData>, mode: GraphMode) -> impl IntoView {
    let hadith_only = matches!(mode, GraphMode::HadithOnly(_));
    let hadiths = data.nodes.iter().filter(|n| n.hadith).count();
    let params = leptos_router::hooks::use_query_map().get_untracked();
    let target = params
        .get("hadis")
        .map(|id| (true, id))
        .or_else(|| params.get("ayat").map(|id| (false, id)));
    let initial = target.as_ref().and_then(|(hadith, id)| {
        data.nodes
            .iter()
            .position(|n| n.hadith == *hadith && n.reference == *id)
    });
    let selected = RwSignal::new(initial);
    let flags: Vec<u8> = data.nodes.iter().map(|n| u8::from(n.hadith)).collect();
    let labels: Vec<&str> = data.nodes.iter().map(|n| n.label.as_str()).collect();
    let refs: Vec<&str> = data.nodes.iter().map(|n| n.reference.as_str()).collect();
    let topology =
        serde_json::to_string(&(&flags, &labels, &refs, &data.edges)).unwrap_or_default();
    let count = data.edges.len() / 2;
    let ayahs = data.nodes.len() - hadiths;
    let node_index = Arc::new(
        data.nodes
            .iter()
            .enumerate()
            .map(|(i, n)| ((n.hadith, n.reference.clone()), i))
            .collect::<HashMap<_, _>>(),
    );
    // Use an Effect + plain signal so selecting a node never trips the outer Suspense.
    let (detail, set_detail) = signal(DetailState::Idle);
    let req_seq = StoredValue::new(0u32);
    Effect::new({
        let data = data.clone();
        let mode = mode.clone();
        move |_| {
            let seq = req_seq.get_value().wrapping_add(1);
            req_seq.set_value(seq);
            let Some(target) = selected
                .get()
                .and_then(|id| data.nodes.get(id).map(|n| (n.hadith, n.reference.clone())))
            else {
                set_detail.set(DetailState::Idle);
                return;
            };
            let mode = mode.clone();
            set_detail.set(DetailState::Loading);
            leptos::task::spawn_local(async move {
                let result = match mode {
                    GraphMode::Bipartite(query) => get_graph_node(query, target.0, target.1).await,
                    GraphMode::HadithOnly(query) => get_hadith_graph_node(query, target.1).await,
                };
                if req_seq.try_get_value() != Some(seq) {
                    return;
                }
                match result {
                    Ok(info) => {
                        let _ = set_detail.try_set(DetailState::Ready(info));
                    }
                    Err(error) => {
                        let _ = set_detail.try_set(DetailState::Error(error.to_string()));
                    }
                }
            });
        }
    });
    let data_for_aside = data.clone();
    let tools_class = if hadith_only {
        "graph-tools is-hadith-only"
    } else {
        "graph-tools"
    };
    let canvas_aria = if hadith_only {
        "Hubungan kemiripan antar-hadis"
    } else {
        "Hubungan kemiripan hadis dan ayat"
    };
    view! {
        <force-network class="graph-panel" data-topology=topology
            data-selected=move || selected.get().map(|i| i.to_string()).unwrap_or_default()>
            <div class=tools_class>
                {(!hadith_only).then(|| view! {
                    <strong>{format!("{count} pasangan")}</strong>
                })}
                <span class="graph-h">{format!("{hadiths} hadis")}</span>
                {(!hadith_only).then(|| view! {
                    <span class="graph-a">{format!("{ayahs} ayat")}</span>
                })}
                <button aria-label="Perkecil" data-zoom="0.7">"−"</button>
                <button aria-label="Perbesar" data-zoom="1.4">"+"</button>
                <button data-reset="" on:click=move |_| selected.set(None)>"Atur ulang"</button>
            </div>
            <div class="graph-body">
            <canvas tabindex="0" aria-label=canvas_aria
                on:input=move |ev| selected.set(event_target_value(&ev).parse().ok())></canvas>
            <div class="graph-tip" hidden></div>
            <aside aria-live="polite">
                {move || match selected.get().and_then(|id| data_for_aside.nodes.get(id)) {
                    None if target.is_some() && initial.is_none() => view! { <p>"Titik yang dituju tidak ada dalam hasil ini. Periksa tautan atau ubah filter."</p> }.into_any(),
                    None => view! { <p>"Klik titik untuk melihat isi dan pasangannya. Seret titik untuk memindahkan, seret latar untuk menggeser graf."</p> }.into_any(),
                    Some(node) => {
                        let fallback_label = node.label.clone();
                        let node_index = node_index.clone();
                        match detail.get() {
                            DetailState::Idle | DetailState::Loading => view! {
                                <strong>{fallback_label}</strong>
                                <p class="loading">"Memuat detail…"</p>
                            }.into_any(),
                            DetailState::Error(error) => view! {
                                <strong>{fallback_label}</strong>
                                <p class="error">{format!("Detail titik gagal dimuat. {error}")}</p>
                            }.into_any(),
                            DetailState::Ready(info) => {
                                let auto_open = info.links.len() <= 5;
                                view! {
                                    <strong>{info.label}</strong>
                                    <p>{info.text}</p>
                                    {(!info.arabic.is_empty()).then(|| view! {
                                        <p class="arabic" lang="ar" dir="rtl">{info.arabic}</p>
                                    })}
                                    <strong>{format!("{} pasangan", info.links.len())}</strong>
                                    <div class="graph-links">
                                    {info.links.into_iter().map(|link| {
                                        let target_idx = node_index.get(&(link.hadith, link.reference)).copied();
                                        let focus_label = if link.hadith { "Fokus hadis di graf" } else { "Fokus ayat di graf" };
                                        let meta = link.subtitle.unwrap_or_else(|| {
                                            format!("Embedding {:.3} · TF-IDF {:.3}", link.embedding, link.tfidf)
                                        });
                                        view! {
                                            <details class="graph-link-item" open=auto_open>
                                                <summary>
                                                    <span class="graph-link-label">{link.label}</span>
                                                    <small>{meta}</small>
                                                </summary>
                                                <p>{link.text}</p>
                                                <button type="button" on:click=move |_| {
                                                    if let Some(i) = target_idx {
                                                        selected.set(Some(i));
                                                    }
                                                }>{focus_label}</button>
                                            </details>
                                        }
                                    }).collect_view()}
                                    </div>
                                }.into_any()
                            }
                        }
                    }
                }}
            </aside>
            </div>
        </force-network>
    }
}
