use crate::fetch_json::AsyncStore;
use crate::graph::{GraphData, HadithGraphQuery, Node, NodeDetail, NodeLink};
use crate::hadith::{HadithColumn, HadithDashboardSummary, HadithPairPage, HadithPairRow};
use crate::Direction;
use serde::Deserialize;
use std::collections::HashMap;

static SUMMARY_STORE: AsyncStore<HadithDashboardSummary> =
    AsyncStore::new("/data/hadith_summary.json");
static EDGE_STORE: AsyncStore<HadithEdgeIndex> = AsyncStore::new("/data/hadith_edges.json");

#[derive(Deserialize)]
struct RawHadithItem {
    id: String,
    narrator: String,
    topic: String,
    topic_order: u16,
    matn: String,
    arab: String,
}

#[derive(Deserialize)]
struct RawEdgesExport {
    hadiths: Vec<RawHadithItem>,
    edges: Vec<u32>,
}

struct HadithInfo {
    id: String,
    number: u32,
    narrator: String,
    topic: String,
    topic_lower: String,
    topic_order: u16,
    matn: String,
    matn_snippet: String,
    arab: String,
    search_text: String,
}

struct Edge {
    idx_a: u32,
    idx_b: u32,
    score: f32,
}

pub struct HadithEdgeIndex {
    hadiths: Vec<HadithInfo>,
    id_to_idx: HashMap<String, u32>,
    edges: Vec<Edge>,
    sort_hadith_a: Vec<u32>,
    sort_hadith_b: Vec<u32>,
    sort_topic: Vec<u32>,
    sort_same_topic: Vec<u32>,
}

fn h_order(hadiths: &[HadithInfo], idx: u32) -> u16 {
    hadiths[idx as usize].topic_order
}

fn build_edge_index(raw: RawEdgesExport) -> Result<HadithEdgeIndex, String> {
    if raw.hadiths.is_empty() || raw.edges.len() < 3 {
        return Err("data sisi hadis kosong".to_owned());
    }
    let mut id_to_idx = HashMap::with_capacity(raw.hadiths.len());
    let mut hadiths = Vec::with_capacity(raw.hadiths.len());
    for item in raw.hadiths {
        let number = item.id.parse::<u32>().unwrap_or(0);
        let search_text =
            format!("{} {} {} {}", item.id, item.narrator, item.matn, item.arab).to_lowercase();
        let matn_snippet = item.matn.chars().take(260).collect();
        let topic_lower = item.topic.to_lowercase();
        let idx = hadiths.len() as u32;
        id_to_idx.insert(item.id.clone(), idx);
        hadiths.push(HadithInfo {
            id: item.id,
            number,
            narrator: item.narrator,
            topic: item.topic,
            topic_lower,
            topic_order: item.topic_order,
            matn: item.matn,
            matn_snippet,
            arab: item.arab,
            search_text,
        });
    }
    let mut edges = Vec::with_capacity(raw.edges.len() / 3);
    for chunk in raw.edges.as_chunks::<3>().0 {
        edges.push(Edge {
            idx_a: chunk[0],
            idx_b: chunk[1],
            score: chunk[2] as f32 / 100_000.0,
        });
    }
    let sort_by_key = |key_fn: fn(&Edge, &[HadithInfo]) -> u32| -> Vec<u32> {
        let mut indices: Vec<u32> = (0..edges.len() as u32).collect();
        indices.sort_unstable_by_key(|&i| (key_fn(&edges[i as usize], &hadiths), i));
        indices
    };
    let sort_hadith_a = sort_by_key(|e, h| h[e.idx_a as usize].number);
    let sort_hadith_b = sort_by_key(|e, h| h[e.idx_b as usize].number);
    let sort_topic = {
        let mut indices: Vec<u32> = (0..edges.len() as u32).collect();
        indices.sort_unstable_by_key(|&i| {
            let e = &edges[i as usize];
            (h_order(&hadiths, e.idx_a), h_order(&hadiths, e.idx_b), i)
        });
        indices
    };
    let sort_same_topic = sort_by_key(|e, h| {
        u32::from(h[e.idx_a as usize].topic_order == h[e.idx_b as usize].topic_order)
    });
    Ok(HadithEdgeIndex {
        hadiths,
        id_to_idx,
        edges,
        sort_hadith_a,
        sort_hadith_b,
        sort_topic,
        sort_same_topic,
    })
}

impl HadithEdgeIndex {
    fn column_order(&self, col: HadithColumn) -> &[u32] {
        match col {
            HadithColumn::HadithA => &self.sort_hadith_a,
            HadithColumn::HadithB => &self.sort_hadith_b,
            HadithColumn::Topic => &self.sort_topic,
            HadithColumn::SameTopic => &self.sort_same_topic,
            HadithColumn::Rank | HadithColumn::Score => &[],
        }
    }

    fn matches_edge(
        &self,
        index: usize,
        min_score: f32,
        hadith_id: Option<&str>,
        narrator: &str,
        topic: &str,
        needle: &str,
    ) -> bool {
        let edge = &self.edges[index];
        if edge.score < min_score {
            return false;
        }
        let a = &self.hadiths[edge.idx_a as usize];
        let b = &self.hadiths[edge.idx_b as usize];
        if let Some(id) = hadith_id {
            if a.id != id && b.id != id {
                return false;
            }
        }
        if !narrator.is_empty() && a.narrator != narrator && b.narrator != narrator {
            return false;
        }
        if !topic.is_empty() && a.topic != topic && b.topic != topic {
            return false;
        }
        needle.is_empty()
            || a.search_text.contains(needle)
            || b.search_text.contains(needle)
            || a.topic_lower.contains(needle)
            || b.topic_lower.contains(needle)
    }

    fn graph_edges(&self, query: &HadithGraphQuery) -> Vec<usize> {
        const MAX_GRAPH_EDGES: usize = 10_000;
        let hadith_id = query
            .hadith_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let narrator = query.narrator.trim();
        let topic = query.topic.trim();
        let needle = query.search.trim().to_lowercase();
        let min_score = if query.min_score.is_finite() {
            query.min_score.clamp(0.80, 1.0)
        } else {
            0.90
        };
        let cutoff = self.edges.partition_point(|edge| edge.score >= min_score);
        let mut out = Vec::new();
        for i in 0..cutoff {
            if self.matches_edge(i, min_score, hadith_id, narrator, topic, &needle) {
                out.push(i);
                if out.len() >= MAX_GRAPH_EDGES {
                    break;
                }
            }
        }
        out
    }

    fn graph(&self, query: &HadithGraphQuery) -> GraphData {
        let mut nodes = Vec::new();
        let mut edges = Vec::new();
        let mut seen = HashMap::<u32, u32>::new();
        for index in self.graph_edges(query) {
            let edge = &self.edges[index];
            for idx in [edge.idx_a, edge.idx_b] {
                let node_id = *seen.entry(idx).or_insert_with(|| {
                    let h = &self.hadiths[idx as usize];
                    let id = nodes.len() as u32;
                    nodes.push(Node {
                        hadith: true,
                        reference: h.id.clone(),
                        label: format!("Hadis {} · {}", h.id, h.narrator),
                    });
                    id
                });
                edges.push(node_id);
            }
        }
        GraphData { nodes, edges }
    }

    fn graph_node(&self, query: &HadithGraphQuery, reference: &str) -> Result<NodeDetail, String> {
        let Some(&target_idx) = self.id_to_idx.get(reference) else {
            return Err("Hadis tidak ditemukan.".to_owned());
        };
        let target = &self.hadiths[target_idx as usize];
        let mut links = Vec::new();
        for index in self.graph_edges(query) {
            let edge = &self.edges[index];
            let other_idx = if edge.idx_a == target_idx {
                edge.idx_b
            } else if edge.idx_b == target_idx {
                edge.idx_a
            } else {
                continue;
            };
            let other = &self.hadiths[other_idx as usize];
            links.push(NodeLink {
                hadith: true,
                reference: other.id.clone(),
                label: format!("Hadis {} · {}", other.id, other.narrator),
                text: other.matn.clone(),
                embedding: edge.score,
                tfidf: 0.0,
                subtitle: Some(format!("BERT {:.1}% · {}", edge.score * 100.0, other.topic)),
            });
        }
        Ok(NodeDetail {
            label: format!("Hadis {} · {}", target.id, target.narrator),
            text: target.matn.clone(),
            arabic: target.arab.clone(),
            links,
        })
    }

    pub fn graph_preview(&self, reference: &str) -> Option<(String, String)> {
        let &idx = self.id_to_idx.get(reference)?;
        let h = &self.hadiths[idx as usize];
        let mut chars = h.matn.trim().chars();
        let head: String = chars.by_ref().take(260).collect();
        let clipped = if chars.next().is_some() {
            format!("{}…", head.trim_end())
        } else {
            head
        };
        Some((format!("Hadis {} · {}", h.id, h.narrator), clipped))
    }

    fn query(
        &self,
        narrator: &str,
        topic: &str,
        search: &str,
        min_score_pct: f32,
        sort_by: Option<(HadithColumn, Direction)>,
        page: usize,
    ) -> HadithPairPage {
        let needle = search.to_lowercase();
        let min_score = (min_score_pct / 100.0).clamp(0.80, 1.0);
        let cutoff = self.edges.partition_point(|edge| edge.score >= min_score);
        let no_filter = narrator.is_empty() && topic.is_empty() && needle.is_empty();
        let page_size = 50;

        let (total_rows, total_pages, page, selected): (usize, usize, usize, Vec<usize>) =
            if no_filter
                && (cutoff == self.edges.len()
                    || sort_by.is_none()
                    || matches!(sort_by, Some((HadithColumn::Rank | HadithColumn::Score, _))))
            {
                let total_rows = cutoff;
                let total_pages = total_rows.div_ceil(page_size).max(1);
                let page = page.clamp(1, total_pages);
                let start = (page - 1) * page_size;
                let take = (total_rows.saturating_sub(start)).min(page_size);
                let selected = match sort_by {
                    None
                    | Some((HadithColumn::Rank, Direction::Asc))
                    | Some((HadithColumn::Score, Direction::Desc)) => {
                        (start..start + take).collect()
                    }
                    Some((HadithColumn::Rank, Direction::Desc))
                    | Some((HadithColumn::Score, Direction::Asc)) => {
                        (0..cutoff).rev().skip(start).take(take).collect()
                    }
                    Some((col, dir)) => {
                        let order = self.column_order(col);
                        if dir == Direction::Desc {
                            order
                                .iter()
                                .rev()
                                .skip(start)
                                .take(take)
                                .map(|&i| i as usize)
                                .collect()
                        } else {
                            order
                                .iter()
                                .skip(start)
                                .take(take)
                                .map(|&i| i as usize)
                                .collect()
                        }
                    }
                };
                (total_rows, total_pages, page, selected)
            } else {
                let mut matched = Vec::new();
                match sort_by {
                    None
                    | Some((HadithColumn::Rank, Direction::Asc))
                    | Some((HadithColumn::Score, Direction::Desc)) => {
                        for i in 0..cutoff {
                            if self.matches_edge(i, min_score, None, narrator, topic, &needle) {
                                matched.push(i);
                            }
                        }
                    }
                    Some((HadithColumn::Rank, Direction::Desc))
                    | Some((HadithColumn::Score, Direction::Asc)) => {
                        for i in (0..cutoff).rev() {
                            if self.matches_edge(i, min_score, None, narrator, topic, &needle) {
                                matched.push(i);
                            }
                        }
                    }
                    Some((col, dir)) => {
                        let order = self.column_order(col);
                        if dir == Direction::Desc {
                            for &i in order.iter().rev() {
                                let idx = i as usize;
                                if self.matches_edge(idx, min_score, None, narrator, topic, &needle)
                                {
                                    matched.push(idx);
                                }
                            }
                        } else {
                            for &i in order.iter() {
                                let idx = i as usize;
                                if self.matches_edge(idx, min_score, None, narrator, topic, &needle)
                                {
                                    matched.push(idx);
                                }
                            }
                        }
                    }
                }
                let total_rows = matched.len();
                let total_pages = total_rows.div_ceil(page_size).max(1);
                let page = page.clamp(1, total_pages);
                let start = (page - 1) * page_size;
                let selected = matched.into_iter().skip(start).take(page_size).collect();
                (total_rows, total_pages, page, selected)
            };
        let rows = selected
            .into_iter()
            .map(|index| {
                let edge = &self.edges[index];
                let a = &self.hadiths[edge.idx_a as usize];
                let b = &self.hadiths[edge.idx_b as usize];
                HadithPairRow {
                    rank: index + 1,
                    hadith_id_a: a.id.clone(),
                    narrator_a: a.narrator.clone(),
                    hadith_id_b: b.id.clone(),
                    narrator_b: b.narrator.clone(),
                    similarity_pct: edge.score * 100.0,
                    same_topic: a.topic_order == b.topic_order,
                    topic_a: a.topic.clone(),
                    topic_b: b.topic.clone(),
                    arab_a_snippet: a.arab.clone(),
                    arab_b_snippet: b.arab.clone(),
                    matn_a_snippet: a.matn_snippet.clone(),
                    matn_b_snippet: b.matn_snippet.clone(),
                }
            })
            .collect();
        HadithPairPage {
            rows,
            total_rows,
            page,
            page_size,
            total_pages,
        }
    }
}

pub async fn summary() -> Result<HadithDashboardSummary, String> {
    SUMMARY_STORE
        .get_or_load::<HadithDashboardSummary>(Ok)
        .await
        .cloned()
}

pub async fn query_pairs(
    narrator: String,
    topic: String,
    search: String,
    min_score_pct: f32,
    sort_by: Option<(HadithColumn, Direction)>,
    page: usize,
) -> Result<HadithPairPage, String> {
    let idx = EDGE_STORE.get_or_load(build_edge_index).await?;
    Ok(idx.query(
        narrator.trim(),
        topic.trim(),
        search.trim(),
        min_score_pct,
        sort_by,
        page,
    ))
}

pub async fn query_graph(query: HadithGraphQuery) -> Result<GraphData, String> {
    let idx = EDGE_STORE.get_or_load(build_edge_index).await?;
    Ok(idx.graph(&query))
}

pub async fn query_graph_node(
    query: HadithGraphQuery,
    reference: String,
) -> Result<NodeDetail, String> {
    let idx = EDGE_STORE.get_or_load(build_edge_index).await?;
    idx.graph_node(&query, &reference)
}

pub fn preview_cached(reference: &str) -> Option<(String, String)> {
    EDGE_STORE.try_get()?.graph_preview(reference)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_exported_hadith_summary_and_edges() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let summary_raw = std::fs::read_to_string(base.join("data/hadith_summary.json")).unwrap();
        let summary: HadithDashboardSummary = serde_json::from_str(&summary_raw).unwrap();
        assert_eq!(summary.total_hadiths, 3_648);
        assert_eq!(summary.edges_gt80_full, 121_669);

        let edges_raw = std::fs::read_to_string(base.join("data/hadith_edges.json")).unwrap();
        let raw: RawEdgesExport = serde_json::from_str(&edges_raw).unwrap();
        let idx = build_edge_index(raw).unwrap();
        assert_eq!(idx.edges.len(), 121_669);
        assert_eq!(idx.hadiths.len(), 2_359);

        let page = idx.query("", "", "", 80.0, None, 1);
        assert_eq!(page.total_rows, 121_669);
        assert_eq!(page.rows.len(), 50);
    }
}
