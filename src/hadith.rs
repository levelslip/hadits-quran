use crate::{jumlah, narrator_color, Direction, NarratorSegment};
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub enum HadithColumn {
    Rank,
    HadithA,
    HadithB,
    Topic,
    Score,
    SameTopic,
}

impl HadithColumn {
    fn next_sort(current: Option<(Self, Direction)>, clicked: Self) -> Option<(Self, Direction)> {
        match current {
            Some((c, Direction::Desc)) if c == clicked => Some((clicked, Direction::Asc)),
            Some((c, Direction::Asc)) if c == clicked => None,
            _ => Some((clicked, Direction::Desc)),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct HistogramBin {
    pub bin_start: f32,
    pub bin_end: f32,
    pub label: String,
    pub pair_count: usize,
    pub pct_of_pairs: f32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct MatrixCell {
    pub row: String,
    pub col: String,
    pub is_same: bool,
    pub pairs_gt_80: usize,
    pub pct_pairs_gt_80: f32,
    pub mean_similarity: f32,
    pub max_similarity: f32,
    pub tfidf_pairs_gt_80: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ThresholdRow {
    pub label: String,
    pub cross_narrator_pairs: usize,
    pub unique_hadiths: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct HadithTopicSummary {
    pub topic_id: usize,
    pub label: String,
    pub keywords: String,
    pub hadith_count: usize,
    pub avg_max_cross_sim: f32,
    pub narrators: Vec<NarratorSegment>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct HadithNarratorInfo {
    pub name: String,
    pub hadith_count: usize,
    pub pair_count: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct HadithNarratorStats {
    pub narrator: String,
    pub pair_count: usize,
    pub hadith_count: usize,
    pub bert_mean: f32,
    pub bert_median: f32,
    pub bert_p95: f32,
    pub bert_p99: f32,
    pub bert_max: f32,
    pub thresholds: Vec<ThresholdRow>,
    pub bert_histogram: Vec<HistogramBin>,
    pub topic_counts: HashMap<String, usize>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct HadithDashboardSummary {
    pub bert_model: String,
    pub topic_labeler: String,
    pub total_hadiths: usize,
    pub peak_narrator_count: usize,
    pub active_narrator_count: usize,
    pub total_cross_narrator_pairs: usize,
    pub nodes_gt80: usize,
    pub edges_gt80_full: usize,
    pub louvain_communities: usize,
    pub communities_spanning_all_5: usize,
    pub bert_mean: f32,
    pub bert_median: f32,
    pub bert_p95: f32,
    pub bert_p99: f32,
    pub bert_max: f32,
    pub lda_n_topics: usize,
    pub lda_perplexity: f32,
    pub thresholds: Vec<ThresholdRow>,
    pub bert_histogram: Vec<HistogramBin>,
    pub narrators: Vec<String>,
    pub matrix_narrators: Vec<String>,
    pub all_narrators: Vec<HadithNarratorInfo>,
    pub legend_narrators: Vec<String>,
    pub matrix: Vec<MatrixCell>,
    pub topics: Vec<HadithTopicSummary>,
    pub top_pair_count: usize,
    pub narrator_stats: HashMap<String, HadithNarratorStats>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct HadithPairRow {
    pub rank: usize,
    pub hadith_id_a: String,
    pub narrator_a: String,
    pub hadith_id_b: String,
    pub narrator_b: String,
    pub similarity_pct: f32,
    pub topic_a: String,
    pub topic_b: String,
    pub same_topic: bool,
    pub arab_a_snippet: String,
    pub arab_b_snippet: String,
    pub matn_a_snippet: String,
    pub matn_b_snippet: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct HadithPairPage {
    pub rows: Vec<HadithPairRow>,
    pub total_rows: usize,
    pub page: usize,
    pub page_size: usize,
    pub total_pages: usize,
}

pub async fn get_hadith_dashboard_summary() -> Result<HadithDashboardSummary, String> {
    crate::hadith_store::summary().await
}

pub async fn get_hadith_top_pairs(
    narrator: String,
    topic: String,
    search: String,
    min_score_pct: f32,
    sort_by: Option<(HadithColumn, Direction)>,
    page: usize,
) -> Result<HadithPairPage, String> {
    crate::hadith_store::query_pairs(narrator, topic, search, min_score_pct, sort_by, page).await
}

fn parse_score_pct(raw: &str) -> Option<usize> {
    let cleaned = raw.trim().replace(',', ".");
    let value = cleaned.parse::<f32>().ok()?;
    value
        .is_finite()
        .then(|| (value.clamp(0.80, 1.0) * 100.0).round() as usize)
}

#[component]
pub fn HadithDashboardPage() -> impl IntoView {
    let summary = LocalResource::new(get_hadith_dashboard_summary);
    let threshold = RwSignal::new(80_usize);
    let (score_text, set_score_text) = signal("0.80".to_owned());
    Effect::new(move |_| {
        set_score_text.set(format!("{:.2}", threshold.get() as f32 / 100.0));
    });
    let (narrator, set_narrator) = signal(String::new());
    let (topic, set_topic) = signal(String::new());
    let (search, set_search) = signal(String::new());
    let (applied_search, set_applied_search) = signal(String::new());
    let (sort_by, set_sort_by) = signal(None::<(HadithColumn, Direction)>);
    let (page, set_page) = signal(1_usize);

    let pairs = LocalResource::new(move || {
        let (n, t, s, thr, sort, p) = (
            narrator.get(),
            topic.get(),
            applied_search.get(),
            threshold.get(),
            sort_by.get(),
            page.get(),
        );
        get_hadith_top_pairs(n, t, s, thr as f32, sort, p)
    });

    view! {
        <Suspense fallback=|| view! { <p class="loading">"Memuat dasbor hadis…"</p> }>
            {move || Suspend::new(async move {
                match summary.await {
                    Ok(data) => {
                        let max_topic = data
                            .topics
                            .iter()
                            .map(|t| t.hadith_count)
                            .max()
                            .unwrap_or(1)
                            .max(1) as f32;
                        let max_pct = data
                            .matrix
                            .iter()
                            .filter(|c| !c.is_same)
                            .map(|c| c.pct_pairs_gt_80)
                            .fold(0.0_f32, f32::max)
                            .max(0.01);
                        let default_stats = HadithNarratorStats {
                            narrator: String::new(),
                            pair_count: data.top_pair_count,
                            hadith_count: data.nodes_gt80,
                            bert_mean: data.bert_mean,
                            bert_median: data.bert_median,
                            bert_p95: data.bert_p95,
                            bert_p99: data.bert_p99,
                            bert_max: data.bert_max,
                            thresholds: data.thresholds.clone(),
                            bert_histogram: data.bert_histogram.clone(),
                            topic_counts: data
                                .topics
                                .iter()
                                .map(|t| (t.label.clone(), t.hadith_count))
                                .collect(),
                        };
                        let narrator_stats_map = data.narrator_stats.clone();
                        let active_stats = Signal::derive(move || {
                            let selected = narrator.get();
                            narrator_stats_map
                                .get(&selected)
                                .cloned()
                                .unwrap_or_else(|| default_stats.clone())
                        });
                        let active_bins =
                            Signal::derive(move || active_stats.get().bert_histogram);
                        let narrators_for_matrix = data.matrix_narrators.clone();
                        let narrators_for_top_select = data.all_narrators.clone();
                        let narrators_for_filter = data.all_narrators.clone();
                        let legend_narrators = data.legend_narrators.clone();
                        let topics_for_filter = data.topics.clone();
                        let matrix_cells = data.matrix.clone();
                        view! {
                            <header class="corpus-header">
                                <div class="corpus-title">
                                    <h1>"Dasbor hadis"</h1>
                                </div>
                                <dl class="corpus-stats">
                                    <div>
                                        <dt>"Total hadis kohor"</dt>
                                        <dd>{jumlah(data.total_hadiths)}</dd>
                                        <small class="corpus-sub">{format!("{} perawi teratas", jumlah(data.peak_narrator_count))}</small>
                                    </div>
                                    <div>
                                        <dt>"Node graf"</dt>
                                        <dd>{jumlah(data.nodes_gt80)}</dd>
                                        <small class="corpus-sub">{format!("{} perawi aktif", jumlah(data.active_narrator_count))}</small>
                                    </div>
                                    <div><dt>"Pasangan lintas-perawi"</dt><dd>{jumlah(data.edges_gt80_full)}</dd></div>
                                </dl>
                            </header>

                            <section class="filters filters-global filters-hadith-top" aria-label="Filter global perawi dan skor" data-hadith-filter="true">
                                <form on:submit=move |ev| ev.prevent_default()>
                                    <label class="narrator-filter">
                                        <span>{format!("Perawi aktif ({})", jumlah(data.active_narrator_count))}</span>
                                        <select prop:value=move || narrator.get() on:change:target=move |ev| {
                                            set_narrator.set(ev.target().value());
                                            set_page.set(1);
                                        }>
                                            <option value="">{format!("Semua perawi ({})", jumlah(data.active_narrator_count))}</option>
                                            {narrators_for_top_select.into_iter().map(|n| {
                                                let v = n.name.clone();
                                                let label = format!("{} ({})", n.name, jumlah(n.pair_count));
                                                view! { <option value=v>{label}</option> }
                                            }).collect_view()}
                                        </select>
                                    </label>
                                    <label class="threshold-filter">
                                        <span>"Skor minimum BERT (0,80–1,00)"</span>
                                        <div class="threshold-control">
                                            <input type="range" min="80" max="100" step="1" value="80"
                                                prop:value=move || threshold.get().to_string()
                                                on:input:target=move |ev| {
                                                    if let Ok(v) = ev.target().value().parse::<usize>() {
                                                        threshold.set(v.clamp(80, 100));
                                                        set_page.set(1);
                                                    }
                                                } />
                                            <output>{move || format!("{:.2}", threshold.get() as f32 / 100.0).replace('.', ",")}</output>
                                        </div>
                                    </label>
                                    <button type="button"
                                        disabled=move || narrator.get().is_empty() && topic.get().is_empty() && search.get().is_empty() && applied_search.get().is_empty() && threshold.get() == 80 && sort_by.get().is_none()
                                        on:click=move |_| {
                                            set_narrator.set(String::new());
                                            set_topic.set(String::new());
                                            set_search.set(String::new());
                                            set_applied_search.set(String::new());
                                            threshold.set(80);
                                            set_sort_by.set(None);
                                            set_page.set(1);
                                        }>
                                        <span>"Reset filter"</span>
                                        <b aria-hidden="true">"↺"</b>
                                    </button>
                                </form>
                            </section>

                            <section class="analysis" aria-label="Sebaran skor kemiripan antar-hadis">
                                <div class="section-heading">
                                    <div><h2>"Sebaran skor kemiripan antar-hadis"</h2></div>
                                    <span>{
                                        let total_active = jumlah(data.active_narrator_count);
                                        move || {
                                            let n = narrator.get();
                                            if n.is_empty() {
                                                format!("Seluruh {total_active} perawi aktif")
                                            } else {
                                                format!("Filter perawi: {n}")
                                            }
                                        }
                                    }</span>
                                </div>
                                <div class="charts is-single">
                                    <BinnedHistogram title="BERT (mMiniLM)" bins=active_bins threshold=threshold set_page=set_page />
                                </div>
                            </section>

                            <section class="insight-section" aria-label="Matriks lintas-perawi">
                                <div class="section-heading">
                                    <div><h2>"Matriks lintas-perawi"</h2></div>
                                </div>
                                <div class="insight-grid">
                                    <figure class="insight-card matrix-card">
                                        <figcaption>"Persentase pasangan >80% antar-perawi"</figcaption>
                                        <div class="matrix-scroll">
                                            <table class="matrix-table">
                                                <thead>
                                                    <tr>
                                                        <th></th>
                                                        {narrators_for_matrix.iter().map(|col| view! {
                                                            <th scope="col">{col.clone()}</th>
                                                        }).collect_view()}
                                                    </tr>
                                                </thead>
                                                <tbody>
                                                    {narrators_for_matrix.iter().map(|row_name| {
                                                        let cells: Vec<_> = narrators_for_matrix
                                                            .iter()
                                                            .filter_map(|col_name| {
                                                                matrix_cells.iter().find(|c| &c.row == row_name && &c.col == col_name)
                                                            })
                                                            .cloned()
                                                            .collect();
                                                        let row_label = row_name.clone();
                                                        let click_name = row_label.clone();
                                                        let active_name = row_label.clone();
                                                        view! {
                                                            <tr>
                                                                <th scope="row">
                                                                    <button type="button"
                                                                        class=move || if narrator.get() == active_name { "matrix-head-btn selected" } else { "matrix-head-btn" }
                                                                        on:click=move |_| {
                                                                            set_narrator.update(|cur| {
                                                                                if *cur == click_name { cur.clear(); } else { *cur = click_name.clone(); }
                                                                            });
                                                                            set_page.set(1);
                                                                        }>
                                                                        {row_label}
                                                                    </button>
                                                                </th>
                                                                {cells.into_iter().map(|cell| {
                                                                    let alpha = if cell.is_same {
                                                                        0.12
                                                                    } else {
                                                                        0.12 + (cell.pct_pairs_gt_80 / max_pct).clamp(0.0, 1.0) * 0.72
                                                                    };
                                                                    let bg = if cell.is_same {
                                                                        format!("rgba(120, 134, 126, {alpha:.2})")
                                                                    } else {
                                                                        format!("rgba(18, 102, 94, {alpha:.2})")
                                                                    };
                                                                    let fg = if !cell.is_same && alpha > 0.52 {
                                                                        "#f7f9f2"
                                                                    } else {
                                                                        "#152e32"
                                                                    };
                                                                    let kind_label = if cell.is_same { "intra-perawi" } else { "lintas-perawi" };
                                                                    let tip = format!(
                                                                        "{} × {} ({kind_label})\n{} pasangan >80% ({:.2}%)\nMean: {:.3} · Max: {:.3}",
                                                                        cell.row,
                                                                        cell.col,
                                                                        jumlah(cell.pairs_gt_80),
                                                                        cell.pct_pairs_gt_80,
                                                                        cell.mean_similarity,
                                                                        cell.max_similarity,
                                                                    );
                                                                    view! {
                                                                        <td
                                                                            class=if cell.is_same { "matrix-cell is-same" } else { "matrix-cell" }
                                                                            style=format!("background: {bg}; color: {fg}")
                                                                            data-tip=tip
                                                                        >
                                                                            <strong>{format!("{:.2}%", cell.pct_pairs_gt_80)}</strong>
                                                                            <small>{jumlah(cell.pairs_gt_80)}</small>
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

                                    <figure class="insight-card">
                                        <figcaption>{move || {
                                            let n = narrator.get();
                                            if n.is_empty() {
                                                "Sensitivitas ambang BERT (semua perawi)".to_owned()
                                            } else {
                                                format!("Sensitivitas ambang BERT ({n})")
                                            }
                                        }}</figcaption>
                                        <table class="threshold-table">
                                            <thead>
                                                <tr>
                                                    <th scope="col">"Ambang"</th>
                                                    <th scope="col" class="num">"Pasangan"</th>
                                                    <th scope="col" class="num">"Hadis unik"</th>
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {move || active_stats.get().thresholds.into_iter().map(|row| {
                                                    let is_default = row.label == "0.80";
                                                    view! {
                                                        <tr class=if is_default { "is-default" } else { "" }>
                                                            <td>{row.label.replace('.', ",")}</td>
                                                            <td class="score">{jumlah(row.cross_narrator_pairs)}</td>
                                                            <td class="score">{jumlah(row.unique_hadiths)}</td>
                                                        </tr>
                                                    }
                                                }).collect_view()}
                                            </tbody>
                                        </table>
                                    </figure>
                                </div>
                            </section>

                            <section class="insight-section" aria-label="Topik hadis">
                                <div class="section-heading">
                                    <div><h2>"Topik hadis"</h2></div>
                                </div>
                                <div class=move || if narrator.get().is_empty() { "narrator-legend" } else { "narrator-legend has-selection" } aria-label="Perawi">
                                    <span>"Perawi"</span>
                                    {legend_narrators.into_iter().map(|name| {
                                        let color = narrator_color(&name);
                                        if name == "Lainnya" {
                                            view! { <span class="narrator-key"><i style=format!("background: {color}")></i>{name}</span> }.into_any()
                                        } else {
                                            let click_name = name.clone();
                                            let active_name = name.clone();
                                            view! {
                                                <button type="button"
                                                    class=move || if narrator.get() == active_name { "narrator-key selected" } else { "narrator-key" }
                                                    on:click=move |_| {
                                                        set_narrator.update(|cur| {
                                                            if *cur == click_name { cur.clear(); } else { *cur = click_name.clone(); }
                                                        });
                                                        set_page.set(1);
                                                    }>
                                                    <i style=format!("background: {color}")></i>{name}
                                                </button>
                                            }.into_any()
                                        }
                                    }).collect_view()}
                                </div>
                                <figure class="insight-card hadith-topics-card">
                                    {data.topics.into_iter().map(|t| {
                                        let base_width = (t.hadith_count as f32 / max_topic * 100.0).round();
                                        let label_for_click = t.label.clone();
                                        let label_for_count_click = t.label.clone();
                                        let label_for_active = t.label.clone();
                                        let label_for_count = t.label.clone();
                                        let label_for_aria = t.label.clone();
                                        let label_for_bar_aria = t.label.clone();
                                        let label_for_segs = t.label.clone();
                                        let kw = t.keywords;
                                        let tip = format!(
                                            "{} ({} hadis · maks sim {:.3})\nKata kunci: {kw}",
                                            t.label, t.hadith_count, t.avg_max_cross_sim
                                        );
                                        let seg_total = t.narrators.iter().map(|s| s.count).sum::<usize>().max(1) as f32;
                                        view! {
                                            <div class=move || if topic.get() == label_for_active { "hadith-topic-row selected" } else { "hadith-topic-row" }>
                                                <button
                                                    type="button"
                                                    class="hadith-topic-label"
                                                    data-tip=tip
                                                    aria-label=format!("Filter tabel ke topik {label_for_aria}")
                                                    on:click=move |_| {
                                                        set_topic.update(|cur| {
                                                            if *cur == label_for_click {
                                                                cur.clear();
                                                            } else {
                                                                *cur = label_for_click.clone();
                                                            }
                                                        });
                                                        set_page.set(1);
                                                    }
                                                >
                                                    <span>{t.label}</span>
                                                    <small>{kw}</small>
                                                </button>
                                                <div class="bar-track narrator-stack" role="group" aria-label=format!("Perawi pada {label_for_bar_aria}")>
                                                    <div class="bar-fill" style=format!("width: {base_width:.1}%")>
                                                        {t.narrators.into_iter().map(|seg| {
                                                            let share = seg.count as f32 / seg_total * 100.0;
                                                            let color = narrator_color(&seg.name);
                                                            let seg_topic = label_for_segs.clone();
                                                            let seg_topic_sel = label_for_segs.clone();
                                                            let seg_topic_click = label_for_segs.clone();
                                                            let seg_name_dim = seg.name.clone();
                                                            let seg_name_sel = seg.name.clone();
                                                            let seg_name_click = seg.name.clone();
                                                            let seg_tip = format!(
                                                                "{}: {} hadis ({share:.1}%) · Klik untuk filter topik & {}",
                                                                seg.name, seg.count, seg.name
                                                            );
                                                            let seg_aria = seg_tip.clone();
                                                            view! {
                                                                <button
                                                                    type="button"
                                                                    class=move || {
                                                                        let active_n = narrator.get();
                                                                        let is_selected = topic.get() == seg_topic_sel && active_n == seg_name_sel;
                                                                        let is_dimmed = !active_n.is_empty() && active_n != seg_name_dim;
                                                                        if is_selected {
                                                                            "bar-segment selected"
                                                                        } else if is_dimmed {
                                                                            "bar-segment is-dimmed"
                                                                        } else {
                                                                            "bar-segment"
                                                                        }
                                                                    }
                                                                    style=format!("width: {share:.2}%; background: {color}")
                                                                    data-tip=seg_tip
                                                                    aria-label=seg_aria
                                                                    aria-pressed=move || (topic.get() == seg_topic && narrator.get() == seg.name).to_string()
                                                                    on:click=move |_| {
                                                                        if topic.get_untracked() == seg_topic_click && narrator.get_untracked() == seg_name_click {
                                                                            set_narrator.set(String::new());
                                                                        } else {
                                                                            set_topic.set(seg_topic_click.clone());
                                                                            set_narrator.set(seg_name_click.clone());
                                                                        }
                                                                        set_page.set(1);
                                                                    }
                                                                ></button>
                                                            }
                                                        }).collect_view()}
                                                    </div>
                                                </div>
                                                <button
                                                    type="button"
                                                    class="hadith-topic-count"
                                                    on:click=move |_| {
                                                        set_topic.update(|cur| {
                                                            if *cur == label_for_count_click {
                                                                cur.clear();
                                                            } else {
                                                                *cur = label_for_count_click.clone();
                                                            }
                                                        });
                                                        set_page.set(1);
                                                    }
                                                >
                                                    <b>{move || {
                                                        let n = narrator.get();
                                                        if n.is_empty() {
                                                            jumlah(t.hadith_count)
                                                        } else {
                                                            let c = active_stats.get().topic_counts.get(&label_for_count).copied().unwrap_or_default();
                                                            format!("{c} / {}", t.hadith_count)
                                                        }
                                                    }}</b>
                                                </button>
                                            </div>
                                        }
                                    }).collect_view()}
                                </figure>
                            </section>

                            <section class="filters filters-hadith" aria-label="Filter pasangan hadis" data-hadith-filter="true">
                                <div class="filter-intro"><strong>"Filter pasangan hadis"</strong></div>
                                <form on:submit=move |ev| {
                                    ev.prevent_default();
                                    if let Some(pct) = parse_score_pct(&score_text.get()) {
                                        threshold.set(pct);
                                    } else {
                                        set_score_text.set(format!("{:.2}", threshold.get() as f32 / 100.0));
                                    }
                                    set_applied_search.set(search.get());
                                    set_page.set(1);
                                }>
                                    <label>
                                        <span>"Perawi"</span>
                                        <select prop:value=move || narrator.get() on:change:target=move |ev| {
                                            set_narrator.set(ev.target().value());
                                            set_page.set(1);
                                        }>
                                            <option value="">"Semua perawi"</option>
                                            {narrators_for_filter.into_iter().map(|n| {
                                                let v = n.name.clone();
                                                view! { <option value=v>{n.name}</option> }
                                            }).collect_view()}
                                        </select>
                                    </label>
                                    <label>
                                        <span>"Topik"</span>
                                        <select prop:value=move || topic.get() on:change:target=move |ev| {
                                            set_topic.set(ev.target().value());
                                            set_page.set(1);
                                        }>
                                            <option value="">"Semua topik"</option>
                                            {topics_for_filter.into_iter().map(|t| {
                                                let v = t.label.clone();
                                                view! { <option value=v>{t.label}</option> }
                                            }).collect_view()}
                                        </select>
                                    </label>
                                    <label class="score-number-filter">
                                        <span>"Skor BERT (0,80–1,00)"</span>
                                        <input type="number" min="0.80" max="1.00" step="0.01"
                                            prop:value=move || score_text.get()
                                            on:input:target=move |ev| set_score_text.set(ev.target().value())
                                            on:change:target=move |ev| {
                                                if let Some(pct) = parse_score_pct(&ev.target().value()) {
                                                    threshold.set(pct);
                                                    set_page.set(1);
                                                } else {
                                                    set_score_text.set(format!("{:.2}", threshold.get() as f32 / 100.0));
                                                }
                                            } />
                                    </label>
                                    <label class="search-field-wide">
                                        <span>"Kata kunci"</span>
                                        <input type="search" prop:value=move || search.get()
                                            placeholder="Cari ID hadis, perawi, topik, atau cuplikan matn"
                                            on:input:target=move |ev| {
                                                let val = ev.target().value();
                                                set_search.set(val.clone());
                                                set_applied_search.set(val);
                                                set_page.set(1);
                                            } />
                                    </label>
                                    <button type="button"
                                        disabled=move || narrator.get().is_empty() && topic.get().is_empty() && search.get().is_empty() && applied_search.get().is_empty() && threshold.get() == 80 && sort_by.get().is_none()
                                        on:click=move |_| {
                                            set_narrator.set(String::new());
                                            set_topic.set(String::new());
                                            set_search.set(String::new());
                                            set_applied_search.set(String::new());
                                            threshold.set(80);
                                            set_sort_by.set(None);
                                            set_page.set(1);
                                        }>
                                        <span>"Reset filter"</span>
                                        <b aria-hidden="true">"↺"</b>
                                    </button>
                                </form>
                            </section>
                        }.into_any()
                    }
                    Err(error) => view! { <p class="error" role="alert">{format!("Dasbor hadis gagal dimuat: {error}")}</p> }.into_any(),
                }
            })}
        </Suspense>

        <Transition fallback=|| view! { <p class="loading">"Memuat pasangan hadis…"</p> }>
            {move || Suspend::new(async move {
                match pairs.await {
                    Ok(data) => {
                        let start = if data.total_rows == 0 { 0 } else { (data.page - 1) * data.page_size + 1 };
                        let end = (start + data.rows.len()).saturating_sub(1);
                        let prev = data.page > 1;
                        let next = data.page < data.total_pages;
                        view! {
                            <section class="results" aria-label="Pasangan hadis lintas-perawi teratas" data-hadith-only="true">
                                <div class="results-heading">
                                    <div class="results-title">
                                        <h2>"Pasangan hadis lintas-perawi"</h2>
                                        <p>{format!("{start}–{end} dari {} pasangan", data.total_rows)}</p>
                                    </div>
                                    <nav class="pagination" aria-label="Navigasi halaman pasangan hadis">
                                        <button type="button" disabled=!prev on:click=move |_| set_page.update(|p| *p = p.saturating_sub(1).max(1))>"Sebelumnya"</button>
                                        <span>{format!("Halaman {} dari {}", data.page, data.total_pages)}</span>
                                        <button type="button" disabled=!next on:click=move |_| set_page.update(|p| *p = p.saturating_add(1))>"Berikutnya"</button>
                                    </nav>
                                </div>
                                <div class="table-scroll">
                                    <table class="hadith-pairs-table">
                                        <thead>
                                            <tr>
                                                {[
                                                    (HadithColumn::Rank, "Peringkat"),
                                                    (HadithColumn::HadithA, "Hadis A"),
                                                    (HadithColumn::HadithB, "Hadis B"),
                                                    (HadithColumn::Topic, "Topik"),
                                                    (HadithColumn::Score, "BERT"),
                                                    (HadithColumn::SameTopic, "Kecocokan"),
                                                ].into_iter().map(|(col, label)| {
                                                    let dir = move || sort_by.get().filter(|(c, _)| *c == col).map(|(_, d)| d);
                                                    view! {
                                                        <th scope="col" aria-sort=move || match dir() {
                                                            Some(Direction::Desc) => "descending",
                                                            Some(Direction::Asc) => "ascending",
                                                            None => "none",
                                                        }>
                                                            <button type="button" class="sort-button" on:click=move |_| {
                                                                set_sort_by.update(|cur| *cur = HadithColumn::next_sort(*cur, col));
                                                                set_page.set(1);
                                                            }>
                                                                {label}
                                                                <span aria-hidden="true">{move || match dir() {
                                                                    Some(Direction::Desc) => "↓",
                                                                    Some(Direction::Asc) => "↑",
                                                                    None => "↕",
                                                                }}</span>
                                                            </button>
                                                        </th>
                                                    }
                                                }).collect_view()}
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {data.rows.into_iter().map(|row| {
                                                let detail_id = format!("pair-h-{}", row.rank);
                                                let row_aria = format!("Tampilkan matn hadis {} dan {}", row.hadith_id_a, row.hadith_id_b);
                                                let color_a = narrator_color(&row.narrator_a);
                                                let color_b = narrator_color(&row.narrator_b);
                                                let topic_text = if row.same_topic {
                                                    row.topic_a.clone()
                                                } else {
                                                    format!("{} ↔ {}", row.topic_a, row.topic_b)
                                                };
                                                view! {
                                                    <tr class="pair">
                                                        <td>
                                                            <button type="button" class="row-toggle" aria-expanded="false" aria-controls=detail_id.clone() aria-label=row_aria>
                                                                <span aria-hidden="true">"›"</span>{format!("#{}", row.rank)}
                                                            </button>
                                                        </td>
                                                        <td>
                                                            <strong>{format!("Hadis {}", row.hadith_id_a)}</strong>
                                                            <small class="narrator-tag" style=format!("color: {color_a}")>{row.narrator_a.clone()}</small>
                                                        </td>
                                                        <td>
                                                            <strong>{format!("Hadis {}", row.hadith_id_b)}</strong>
                                                            <small class="narrator-tag" style=format!("color: {color_b}")>{row.narrator_b.clone()}</small>
                                                        </td>
                                                        <td>{topic_text}</td>
                                                        <td class="score">{format!("{:.1}%", row.similarity_pct)}</td>
                                                        <td>
                                                            <span class=if row.same_topic { "pair-badge is-same-topic" } else { "pair-badge" }>
                                                                {if row.same_topic { "Topik sama" } else { "Lintas topik" }}
                                                            </span>
                                                        </td>
                                                    </tr>
                                                    <tr class="detail-row" id=detail_id hidden>
                                                        <td colspan="6">
                                                            <div class="reading">
                                                                <section>
                                                                    <p class="reading-label">{format!("Hadis {} · {} · {}", row.hadith_id_a, row.narrator_a, row.topic_a)}</p>
                                                                    <p>{row.matn_a_snippet}</p>
                                                                    {(!row.arab_a_snippet.is_empty()).then(|| view! {
                                                                        <p class="arabic" lang="ar" dir="rtl">{row.arab_a_snippet}</p>
                                                                    })}
                                                                </section>
                                                                <section>
                                                                    <p class="reading-label">{format!("Hadis {} · {} · {}", row.hadith_id_b, row.narrator_b, row.topic_b)}</p>
                                                                    <p>{row.matn_b_snippet}</p>
                                                                    {(!row.arab_b_snippet.is_empty()).then(|| view! {
                                                                        <p class="arabic" lang="ar" dir="rtl">{row.arab_b_snippet}</p>
                                                                    })}
                                                                </section>
                                                            </div>
                                                        </td>
                                                    </tr>
                                                }
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                </div>
                                <nav class="pagination bottom-pagination" aria-label="Navigasi bawah halaman pasangan hadis">
                                    <button type="button" disabled=!prev on:click=move |_| set_page.update(|p| *p = p.saturating_sub(1).max(1))>"Sebelumnya"</button>
                                    <span>{format!("Halaman {} dari {}", data.page, data.total_pages)}</span>
                                    <button type="button" disabled=!next on:click=move |_| set_page.update(|p| *p = p.saturating_add(1))>"Berikutnya"</button>
                                </nav>
                            </section>
                        }.into_any()
                    }
                    Err(error) => view! { <p class="error" role="alert">{format!("Pasangan hadis gagal dimuat: {error}")}</p> }.into_any(),
                }
            })}
        </Transition>
    }
}

#[component]
fn BinnedHistogram(
    title: &'static str,
    bins: Signal<Vec<HistogramBin>>,
    threshold: RwSignal<usize>,
    set_page: WriteSignal<usize>,
) -> impl IntoView {
    view! {
        <figure class="score-card">
            <figcaption>{title}</figcaption>
            <div class="score-count">{move || {
                let current_bins = bins.get();
                let thr = threshold.get();
                let count: usize = current_bins
                    .iter()
                    .filter(|b| (b.bin_start * 100.0).round() as usize >= thr)
                    .map(|b| b.pair_count)
                    .sum();
                let share: f32 = current_bins
                    .iter()
                    .filter(|b| (b.bin_start * 100.0).round() as usize >= thr)
                    .map(|b| b.pct_of_pairs)
                    .sum();
                let share_str = format!("{share:.2}%").replace('.', ",");
                view! { <strong>{jumlah(count)}</strong>" pasangan lolos "<b>{share_str}</b> }
            }}</div>
            <div class="score-bars">
                {move || {
                    let current_bins = bins.get();
                    let peak = current_bins.iter().map(|b| b.pair_count).max().unwrap_or(1).max(1);
                    current_bins
                        .into_iter()
                        .map(|bin| {
                            let bin_pct = (bin.bin_start * 100.0).round() as usize;
                            let height = bin.pair_count as f64 / peak as f64 * 100.0;
                            let min_px = usize::from(bin.pair_count > 0) * 2;
                            let label = format!(
                                "Skor {} · {} pasangan ({:.2}%)",
                                bin.label,
                                jumlah(bin.pair_count),
                                bin.pct_of_pairs
                            );
                            view! {
                                <button type="button" data-tip=label.clone() aria-label=label
                                    class:passed=move || { bin_pct >= threshold.get() }
                                    on:click=move |_| {
                                        threshold.set(bin_pct);
                                        set_page.set(1);
                                    }>
                                    <i style=format!("height:{height}%;min-height:{min_px}px")></i>
                                </button>
                            }
                        })
                        .collect_view()
                }}
                <span style:left=move || format!("{}%", (threshold.get().saturating_sub(80) * 5).min(100))></span>
            </div>
            <div class="score-axis"><span>"0,80"</span><span>"0,85"</span><span>"0,90"</span><span>"0,95"</span><span>"1,00"</span></div>
        </figure>
    }
}
