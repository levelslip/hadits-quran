use crate::fetch_json::AsyncStore;
use crate::graph::{GraphData, Node, NodeDetail, NodeLink};
use crate::{
    Column, DashboardSummary, Direction, KitabTopicCount, NarratorCount, NarratorSegment, PairPage,
    PairQuery, PairRow, ScoreFilter, SurahBreakdown, SurahCount, SurahTopicCount, TopicBreakdown,
    TopicCount, TopicSurahRow,
};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

const HISTOGRAM_BINS: usize = 101;
const TOP_LEGEND_NARRATORS: usize = 5;

static QURAN_STORE: AsyncStore<Dataset> = AsyncStore::new("/data/quran_hadith.json");

#[derive(Deserialize)]
struct RawQHadith {
    id: String,
    kitab: String,
    narrator: String,
    matn: String,
    arabic: String,
    topic_label: String,
}

#[derive(Deserialize)]
struct RawQAyah {
    reference: String,
    surah_name: String,
    surah_number: u32,
    ayah_number: u32,
    arabic: String,
    translation: String,
}

#[derive(Deserialize)]
struct RawQuranHadithExport {
    hadiths: Vec<RawQHadith>,
    ayahs: Vec<RawQAyah>,
    pairs: Vec<(usize, usize, u32, f32, f32, f32, f32)>,
}

#[derive(Debug)]
struct Hadith {
    number: u32,
    id: String,
    kitab: String,
    narrator: String,
    matn: String,
    arabic: String,
    topic_label: String,
    search_text: String,
}

#[derive(Debug)]
struct Ayah {
    number: (u32, u32),
    reference: String,
    surah_name: String,
    arabic: String,
    translation: String,
    search_text: String,
}

#[derive(Debug)]
struct Pair {
    hadith: usize,
    ayah: usize,
    topic_id: u32,
    embedding: f32,
    embedding_excess: f32,
    tfidf: f32,
    tfidf_excess: f32,
}

#[derive(Debug)]
pub struct Dataset {
    pairs: Vec<Pair>,
    hadiths: Vec<Hadith>,
    ayahs: Vec<Ayah>,
    top_narrators: HashSet<String>,
    summary: DashboardSummary,
    surah_breakdown: SurahBreakdown,
}

fn count_map(counts: HashMap<String, usize>) -> Vec<SurahCount> {
    counts
        .into_iter()
        .map(|(name, pair_count)| SurahCount {
            name,
            pair_count,
            ayah_count: 0,
            strong_ayah_count: 0,
            narrators: Vec::new(),
        })
        .collect()
}

fn grouped_segments<K: AsRef<str>>(
    counts: Option<&HashMap<K, usize>>,
    top_narrators: &HashSet<String>,
) -> Vec<NarratorSegment> {
    let mut segments = Vec::new();
    let mut other = 0_usize;
    if let Some(items) = counts {
        for (name, &count) in items {
            let key = name.as_ref();
            if top_narrators.contains(key) {
                segments.push(NarratorSegment {
                    name: key.to_owned(),
                    count,
                });
            } else {
                other += count;
            }
        }
    }
    segments.sort_by(|a, b| a.name.cmp(&b.name));
    if other > 0 {
        segments.push(NarratorSegment {
            name: "Lainnya".to_owned(),
            count: other,
        });
    }
    segments
}

fn increment_histogram(histogram: &mut [usize], score: f32) {
    let mut index = (score * 100.0).round() as usize;
    if index as f32 / 100.0 > score {
        index = index.saturating_sub(1);
    }
    histogram[index] += 1;
}

fn build_dataset(raw: RawQuranHadithExport) -> Result<Dataset, String> {
    let mut hadiths = Vec::with_capacity(raw.hadiths.len());
    let mut narrator_hadiths = HashMap::<String, HashSet<usize>>::new();
    for (idx, h) in raw.hadiths.into_iter().enumerate() {
        let number = h.id.parse::<u32>().unwrap_or(0);
        let search_text = format!("{} {}", h.id, h.matn).to_lowercase();
        narrator_hadiths
            .entry(h.narrator.clone())
            .or_default()
            .insert(idx);
        hadiths.push(Hadith {
            number,
            id: h.id,
            kitab: h.kitab,
            narrator: h.narrator,
            matn: h.matn,
            arabic: h.arabic,
            topic_label: h.topic_label,
            search_text,
        });
    }
    let ayahs: Vec<Ayah> = raw
        .ayahs
        .into_iter()
        .map(|a| {
            let search_text = format!(
                "{} {} {} {}",
                a.reference, a.surah_name, a.translation, a.arabic
            )
            .to_lowercase();
            Ayah {
                number: (a.surah_number, a.ayah_number),
                reference: a.reference,
                surah_name: a.surah_name,
                arabic: a.arabic,
                translation: a.translation,
                search_text,
            }
        })
        .collect();

    let mut pairs = Vec::with_capacity(raw.pairs.len());
    let mut surah_pairs = HashMap::<String, usize>::new();
    let mut surah_topic_pairs = HashMap::<(String, String), usize>::new();
    let mut kitab_topic_pairs = HashMap::<(String, String), usize>::new();
    let mut embedding_histogram = vec![0; HISTOGRAM_BINS];
    let mut tfidf_histogram = vec![0; HISTOGRAM_BINS];

    for (hadith, ayah, topic_id, embedding, embedding_excess, tfidf, tfidf_excess) in raw.pairs {
        *surah_pairs
            .entry(ayahs[ayah].surah_name.clone())
            .or_default() += 1;
        *surah_topic_pairs
            .entry((
                ayahs[ayah].surah_name.clone(),
                hadiths[hadith].topic_label.clone(),
            ))
            .or_default() += 1;
        *kitab_topic_pairs
            .entry((
                hadiths[hadith].kitab.clone(),
                hadiths[hadith].topic_label.clone(),
            ))
            .or_default() += 1;
        increment_histogram(&mut embedding_histogram, embedding);
        increment_histogram(&mut tfidf_histogram, tfidf);
        pairs.push(Pair {
            hadith,
            ayah,
            topic_id,
            embedding,
            embedding_excess,
            tfidf,
            tfidf_excess,
        });
    }

    if pairs.is_empty() {
        return Err("data similarity tidak memiliki pasangan".to_owned());
    }

    let mut narrator_counts: Vec<_> = narrator_hadiths
        .into_iter()
        .map(|(name, hs)| NarratorCount {
            name,
            hadith_count: hs.len(),
        })
        .collect();
    narrator_counts.sort_by(|left, right| {
        right
            .hadith_count
            .cmp(&left.hadith_count)
            .then_with(|| left.name.cmp(&right.name))
    });
    let mut legend_narrators: Vec<String> = narrator_counts
        .iter()
        .take(TOP_LEGEND_NARRATORS)
        .map(|n| n.name.clone())
        .collect();
    let top_narrators: HashSet<String> = legend_narrators.iter().cloned().collect();
    if narrator_counts.len() > top_narrators.len() {
        legend_narrators.push("Lainnya".to_owned());
    }

    let mut topic_narrators = HashMap::<String, HashMap<String, usize>>::new();
    for hadith in &hadiths {
        *topic_narrators
            .entry(hadith.topic_label.clone())
            .or_default()
            .entry(hadith.narrator.clone())
            .or_default() += 1;
    }

    let mut surah_narrators = HashMap::<String, HashMap<String, usize>>::new();
    let mut surah_ayahs = HashMap::<String, HashSet<usize>>::new();
    let mut surah_strong_ayahs = HashMap::<String, HashSet<usize>>::new();
    let mut surah_topic_narrators = HashMap::<(String, String), HashMap<String, usize>>::new();
    let mut kitab_topic_narrators = HashMap::<(String, String), HashMap<String, usize>>::new();
    let mut strong_pair_count = 0_usize;
    let mut strong_hadiths = HashSet::<usize>::new();
    let mut strong_ayahs = HashSet::<usize>::new();
    let mut strong_lex_count = 0_usize;
    let mut strong_by_narrator = HashMap::<String, usize>::new();
    let mut strong_lex_by_narrator = HashMap::<String, usize>::new();
    let mut strong_by_topic = HashMap::<String, usize>::new();

    for pair in &pairs {
        let hadith = &hadiths[pair.hadith];
        let ayah = &ayahs[pair.ayah];
        surah_ayahs
            .entry(ayah.surah_name.clone())
            .or_default()
            .insert(pair.ayah);
        if pair.embedding >= 0.80 {
            strong_pair_count += 1;
            strong_hadiths.insert(pair.hadith);
            strong_ayahs.insert(pair.ayah);
            *strong_by_narrator
                .entry(hadith.narrator.clone())
                .or_default() += 1;
            *strong_by_topic
                .entry(hadith.topic_label.clone())
                .or_default() += 1;
            if pair.tfidf >= 0.10 {
                strong_lex_count += 1;
                *strong_lex_by_narrator
                    .entry(hadith.narrator.clone())
                    .or_default() += 1;
            }
            surah_strong_ayahs
                .entry(ayah.surah_name.clone())
                .or_default()
                .insert(pair.ayah);
        }
        *surah_narrators
            .entry(ayah.surah_name.clone())
            .or_default()
            .entry(hadith.narrator.clone())
            .or_default() += 1;
        *surah_topic_narrators
            .entry((ayah.surah_name.clone(), hadith.topic_label.clone()))
            .or_default()
            .entry(hadith.narrator.clone())
            .or_default() += 1;
        *kitab_topic_narrators
            .entry((hadith.kitab.clone(), hadith.topic_label.clone()))
            .or_default()
            .entry(hadith.narrator.clone())
            .or_default() += 1;
    }

    let mut surah_counts = count_map(surah_pairs);
    for item in &mut surah_counts {
        item.ayah_count = surah_ayahs.get(&item.name).map_or(0, HashSet::len);
        item.strong_ayah_count = surah_strong_ayahs.get(&item.name).map_or(0, HashSet::len);
        item.narrators = grouped_segments(surah_narrators.get(&item.name), &top_narrators);
    }
    surah_counts.sort_by(|left, right| {
        right
            .pair_count
            .cmp(&left.pair_count)
            .then_with(|| left.name.cmp(&right.name))
    });
    let mut surah_filter_options: Vec<_> =
        surah_counts.iter().map(|item| item.name.clone()).collect();
    surah_filter_options.sort();

    let mut surah_topic_counts: Vec<_> = surah_topic_pairs
        .into_iter()
        .map(|((surah_name, topic_label), pair_count)| {
            let narrators = grouped_segments(
                surah_topic_narrators.get(&(surah_name.clone(), topic_label.clone())),
                &top_narrators,
            );
            SurahTopicCount {
                surah_name,
                topic_label,
                pair_count,
                narrators,
            }
        })
        .collect();
    surah_topic_counts.sort_by(|left, right| {
        right
            .pair_count
            .cmp(&left.pair_count)
            .then_with(|| left.surah_name.cmp(&right.surah_name))
            .then_with(|| left.topic_label.cmp(&right.topic_label))
    });
    let all_surah_topic_counts = surah_topic_counts.clone();
    surah_topic_counts.truncate(12);

    let mut topic_counts: Vec<_> = topic_narrators
        .iter()
        .map(|(label, counts)| TopicCount {
            label: label.clone(),
            hadith_count: counts.values().sum(),
            narrators: grouped_segments(Some(counts), &top_narrators),
        })
        .collect();
    topic_counts.sort_by(|left, right| {
        right
            .hadith_count
            .cmp(&left.hadith_count)
            .then_with(|| left.label.cmp(&right.label))
    });

    let mut kitab_totals = HashMap::<String, usize>::new();
    for ((kitab, _), count) in &kitab_topic_pairs {
        *kitab_totals.entry(kitab.clone()).or_default() += count;
    }
    let mut kitab_topic_counts: Vec<_> = kitab_topic_pairs
        .into_iter()
        .map(|((kitab, label), pair_count)| KitabTopicCount {
            share_pct: pair_count as f32 / kitab_totals.get(&kitab).copied().unwrap_or(1) as f32
                * 100.0,
            narrators: grouped_segments(
                kitab_topic_narrators.get(&(kitab.clone(), label.clone())),
                &top_narrators,
            ),
            label,
            pair_count,
        })
        .collect();
    kitab_topic_counts.sort_by(|left, right| {
        right
            .pair_count
            .cmp(&left.pair_count)
            .then_with(|| left.label.cmp(&right.label))
    });

    let mut strong_top_topics: Vec<(String, usize)> = strong_by_topic.into_iter().collect();
    strong_top_topics.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    strong_top_topics.truncate(3);

    let mut strong_narrator_rows: Vec<(String, usize, usize)> = strong_by_narrator
        .into_iter()
        .map(|(name, strong)| {
            let lex = strong_lex_by_narrator.get(&name).copied().unwrap_or(0);
            (name, strong, lex)
        })
        .collect();
    strong_narrator_rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    strong_narrator_rows.truncate(TOP_LEGEND_NARRATORS);

    let topic_surah_matrix: Vec<TopicSurahRow> = topic_counts
        .iter()
        .map(|t| {
            let counts = surah_counts
                .iter()
                .take(12)
                .map(|s| {
                    all_surah_topic_counts
                        .iter()
                        .find(|st| st.surah_name == s.name && st.topic_label == t.label)
                        .map_or(0, |st| st.pair_count)
                })
                .collect();
            TopicSurahRow {
                topic_label: t.label.clone(),
                counts,
            }
        })
        .collect();

    let surah_topic_total = all_surah_topic_counts.len();
    let total_pairs = pairs.len();
    let all_surah_counts = surah_counts.clone();
    let summary = DashboardSummary {
        pair_count: total_pairs,
        hadith_count: hadiths.len(),
        ayah_count: ayahs.len(),
        strong_pair_count,
        strong_hadith_count: strong_hadiths.len(),
        strong_ayah_count: strong_ayahs.len(),
        strong_lex_count,
        strong_top_topics,
        strong_narrator_rows,
        topic_surah_matrix,
        surah_topic_total,
        legend_narrators: legend_narrators.clone(),
        narrator_counts,
        surah_counts,
        surah_filter_options,
        surah_topic_counts,
        topic_counts,
        kitab_topic_counts,
        embedding_histogram,
        tfidf_histogram,
    };
    Ok(Dataset {
        pairs,
        hadiths,
        ayahs,
        top_narrators,
        summary,
        surah_breakdown: SurahBreakdown {
            pair_count: total_pairs,
            narrators: legend_narrators,
            surah_counts: all_surah_counts,
            surah_topic_counts: all_surah_topic_counts,
        },
    })
}

impl Dataset {
    fn pair_matches_score(pair: &Pair, method: &str, min_score: f32) -> bool {
        match method {
            "embedding" => pair.embedding >= min_score,
            "tfidf" => pair.tfidf >= min_score,
            _ => pair.embedding >= min_score || pair.tfidf >= min_score,
        }
    }

    fn topic_breakdown(&self, filter: &ScoreFilter) -> TopicBreakdown {
        if !filter.is_active() {
            return TopicBreakdown {
                pair_count: self.summary.pair_count,
                hadith_count: self.summary.hadith_count,
                legend_narrators: self.summary.legend_narrators.clone(),
                narrator_counts: self.summary.narrator_counts.clone(),
                topic_counts: self.summary.topic_counts.clone(),
                kitab_topic_counts: self.summary.kitab_topic_counts.clone(),
            };
        }
        let method = filter.score_method.trim();
        let min_score = filter.normalized_min();
        let mut pair_count = 0_usize;
        let mut seen_hadiths = HashSet::<usize>::new();
        let mut narrator_hadiths = HashMap::<&str, usize>::new();
        let mut topic_hadiths = HashMap::<&str, usize>::new();
        let mut topic_hadith_narrators = HashMap::<&str, HashMap<&str, usize>>::new();
        let mut topic_pairs = HashMap::<&str, usize>::new();
        let mut topic_pair_narrators = HashMap::<&str, HashMap<&str, usize>>::new();
        for pair in &self.pairs {
            if !Self::pair_matches_score(pair, method, min_score) {
                continue;
            }
            let h = &self.hadiths[pair.hadith];
            let narrator = h.narrator.as_str();
            let topic = h.topic_label.as_str();
            pair_count += 1;
            *topic_pairs.entry(topic).or_default() += 1;
            *topic_pair_narrators
                .entry(topic)
                .or_default()
                .entry(narrator)
                .or_default() += 1;
            if seen_hadiths.insert(pair.hadith) {
                *narrator_hadiths.entry(narrator).or_default() += 1;
                *topic_hadiths.entry(topic).or_default() += 1;
                *topic_hadith_narrators
                    .entry(topic)
                    .or_default()
                    .entry(narrator)
                    .or_default() += 1;
            }
        }
        let narrator_counts = self
            .summary
            .narrator_counts
            .iter()
            .map(|item| NarratorCount {
                name: item.name.clone(),
                hadith_count: narrator_hadiths
                    .get(item.name.as_str())
                    .copied()
                    .unwrap_or(0),
            })
            .collect();
        let topic_counts = self
            .summary
            .topic_counts
            .iter()
            .map(|item| TopicCount {
                label: item.label.clone(),
                hadith_count: topic_hadiths.get(item.label.as_str()).copied().unwrap_or(0),
                narrators: grouped_segments(
                    topic_hadith_narrators.get(item.label.as_str()),
                    &self.top_narrators,
                ),
            })
            .collect();
        let denom = pair_count.max(1) as f32;
        let kitab_topic_counts = self
            .summary
            .kitab_topic_counts
            .iter()
            .map(|item| {
                let count = topic_pairs.get(item.label.as_str()).copied().unwrap_or(0);
                KitabTopicCount {
                    label: item.label.clone(),
                    pair_count: count,
                    share_pct: count as f32 / denom * 100.0,
                    narrators: grouped_segments(
                        topic_pair_narrators.get(item.label.as_str()),
                        &self.top_narrators,
                    ),
                }
            })
            .collect();
        TopicBreakdown {
            pair_count,
            hadith_count: seen_hadiths.len(),
            legend_narrators: self.summary.legend_narrators.clone(),
            narrator_counts,
            topic_counts,
            kitab_topic_counts,
        }
    }

    fn surah_breakdown(&self, filter: &ScoreFilter) -> SurahBreakdown {
        if !filter.is_active() {
            return self.surah_breakdown.clone();
        }
        let method = filter.score_method.trim();
        let min_score = filter.normalized_min();
        let mut surah_pairs = HashMap::<&str, usize>::new();
        let mut surah_narrators = HashMap::<&str, HashMap<&str, usize>>::new();
        let mut surah_ayahs = HashMap::<&str, HashSet<usize>>::new();
        let mut surah_strong_ayahs = HashMap::<&str, HashSet<usize>>::new();
        let mut st_pairs = HashMap::<(&str, &str), usize>::new();
        let mut st_narrators = HashMap::<(&str, &str), HashMap<&str, usize>>::new();
        let mut pair_count = 0_usize;
        for pair in &self.pairs {
            if !Self::pair_matches_score(pair, method, min_score) {
                continue;
            }
            let h = &self.hadiths[pair.hadith];
            let a = &self.ayahs[pair.ayah];
            let surah = a.surah_name.as_str();
            let topic = h.topic_label.as_str();
            pair_count += 1;
            *surah_pairs.entry(surah).or_default() += 1;
            *surah_narrators
                .entry(surah)
                .or_default()
                .entry(h.narrator.as_str())
                .or_default() += 1;
            surah_ayahs.entry(surah).or_default().insert(pair.ayah);
            if pair.embedding >= 0.80 {
                surah_strong_ayahs
                    .entry(surah)
                    .or_default()
                    .insert(pair.ayah);
            }
            *st_pairs.entry((surah, topic)).or_default() += 1;
            *st_narrators
                .entry((surah, topic))
                .or_default()
                .entry(h.narrator.as_str())
                .or_default() += 1;
        }
        let surah_counts = self
            .surah_breakdown
            .surah_counts
            .iter()
            .map(|item| {
                let key = item.name.as_str();
                SurahCount {
                    name: item.name.clone(),
                    pair_count: surah_pairs.get(key).copied().unwrap_or(0),
                    ayah_count: surah_ayahs.get(key).map_or(0, HashSet::len),
                    strong_ayah_count: surah_strong_ayahs.get(key).map_or(0, HashSet::len),
                    narrators: grouped_segments(surah_narrators.get(key), &self.top_narrators),
                }
            })
            .collect();
        let surah_topic_counts = self
            .surah_breakdown
            .surah_topic_counts
            .iter()
            .map(|item| {
                let key = (item.surah_name.as_str(), item.topic_label.as_str());
                SurahTopicCount {
                    surah_name: item.surah_name.clone(),
                    topic_label: item.topic_label.clone(),
                    pair_count: st_pairs.get(&key).copied().unwrap_or(0),
                    narrators: grouped_segments(st_narrators.get(&key), &self.top_narrators),
                }
            })
            .collect();
        SurahBreakdown {
            pair_count,
            narrators: self.surah_breakdown.narrators.clone(),
            surah_counts,
            surah_topic_counts,
        }
    }

    fn filtered_summary(&self, query: &PairQuery) -> DashboardSummary {
        let min_emb = if query.min_embedding.is_finite() {
            query.min_embedding.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let min_tfidf = if query.min_tfidf.is_finite() {
            query.min_tfidf.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let min_score = if query.min_score.is_finite() {
            query.min_score.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if query.hadith_id.as_deref().unwrap_or("").is_empty()
            && query.ayah_reference.as_deref().unwrap_or("").is_empty()
            && query.narrator.trim().is_empty()
            && query.topic.trim().is_empty()
            && query.surah.trim().is_empty()
            && query.search.trim().is_empty()
            && query.score_method.trim().is_empty()
            && min_score <= 0.0
            && min_emb <= 0.0
            && min_tfidf <= 0.0
        {
            return self.summary.clone();
        }
        let search = query
            .search
            .trim()
            .chars()
            .take(160)
            .collect::<String>()
            .to_lowercase();
        let narrator = query.narrator.trim();
        let topic = query.topic.trim();
        let surah = query.surah.trim();
        let eval_emb = if min_emb > 0.0 { min_emb } else { 0.80 };
        let eval_tfidf = if min_tfidf > 0.0 { min_tfidf } else { 0.10 };

        let mut embedding_histogram = vec![0; HISTOGRAM_BINS];
        let mut tfidf_histogram = vec![0; HISTOGRAM_BINS];
        let mut pair_count = 0_usize;
        let mut hadiths_seen = HashSet::<usize>::new();
        let mut ayahs_seen = HashSet::<usize>::new();
        let mut strong_pair_count = 0_usize;
        let mut strong_hadiths = HashSet::<usize>::new();
        let mut strong_ayahs = HashSet::<usize>::new();
        let mut strong_lex_count = 0_usize;
        let mut strong_by_narrator = HashMap::<String, usize>::new();
        let mut strong_lex_by_narrator = HashMap::<String, usize>::new();
        let mut strong_by_topic = HashMap::<String, usize>::new();
        let mut topic_narrators = HashMap::<String, HashMap<String, usize>>::new();
        let mut topic_seen = HashSet::<usize>::new();
        let mut surah_pairs = HashMap::<String, usize>::new();
        let mut surah_ayahs = HashMap::<String, HashSet<usize>>::new();
        let mut surah_strong_ayahs = HashMap::<String, HashSet<usize>>::new();
        let mut surah_narrators = HashMap::<String, HashMap<String, usize>>::new();
        let mut surah_topic_pairs = HashMap::<(String, String), usize>::new();

        for pair in &self.pairs {
            let hadith = &self.hadiths[pair.hadith];
            let ayah = &self.ayahs[pair.ayah];
            let exact_match = query.hadith_id.as_ref().is_none_or(|id| id == &hadith.id)
                && query
                    .ayah_reference
                    .as_ref()
                    .is_none_or(|reference| reference == &ayah.reference);
            let narrator_match = narrator.is_empty() || hadith.narrator == narrator;
            let topic_match = topic.is_empty() || hadith.topic_label == topic;
            let surah_match = surah.is_empty() || ayah.surah_name == surah;
            let search_match = search.is_empty()
                || hadith.search_text.contains(&search)
                || ayah.search_text.contains(&search);
            if !(exact_match && search_match) {
                continue;
            }
            let emb_ok = min_emb <= 0.0 || pair.embedding >= min_emb;
            let tfidf_ok = min_tfidf <= 0.0 || pair.tfidf >= min_tfidf;
            let legacy_ok =
                min_score <= 0.0 || Self::pair_matches_score(pair, &query.score_method, min_score);
            if narrator_match && topic_match && surah_match {
                if tfidf_ok && legacy_ok {
                    increment_histogram(&mut embedding_histogram, pair.embedding);
                }
                if emb_ok && legacy_ok {
                    increment_histogram(&mut tfidf_histogram, pair.tfidf);
                }
            }
            if !(emb_ok && tfidf_ok && legacy_ok) {
                continue;
            }

            if narrator_match && surah_match && pair.embedding >= eval_emb {
                *strong_by_topic
                    .entry(hadith.topic_label.clone())
                    .or_default() += 1;
            }
            if topic_match && surah_match && pair.embedding >= eval_emb {
                *strong_by_narrator
                    .entry(hadith.narrator.clone())
                    .or_default() += 1;
                if pair.tfidf >= eval_tfidf {
                    *strong_lex_by_narrator
                        .entry(hadith.narrator.clone())
                        .or_default() += 1;
                }
            }
            if surah_match && topic_seen.insert(pair.hadith) {
                *topic_narrators
                    .entry(hadith.topic_label.clone())
                    .or_default()
                    .entry(hadith.narrator.clone())
                    .or_default() += 1;
            }
            if topic_match {
                *surah_pairs.entry(ayah.surah_name.clone()).or_default() += 1;
                surah_ayahs
                    .entry(ayah.surah_name.clone())
                    .or_default()
                    .insert(pair.ayah);
                if pair.embedding >= eval_emb {
                    surah_strong_ayahs
                        .entry(ayah.surah_name.clone())
                        .or_default()
                        .insert(pair.ayah);
                }
                *surah_narrators
                    .entry(ayah.surah_name.clone())
                    .or_default()
                    .entry(hadith.narrator.clone())
                    .or_default() += 1;
            }
            if narrator_match {
                *surah_topic_pairs
                    .entry((ayah.surah_name.clone(), hadith.topic_label.clone()))
                    .or_default() += 1;
            }

            if !(narrator_match && topic_match && surah_match) {
                continue;
            }

            pair_count += 1;
            hadiths_seen.insert(pair.hadith);
            ayahs_seen.insert(pair.ayah);
            if pair.embedding >= eval_emb {
                strong_pair_count += 1;
                strong_hadiths.insert(pair.hadith);
                strong_ayahs.insert(pair.ayah);
                if pair.tfidf >= eval_tfidf {
                    strong_lex_count += 1;
                }
            }
        }

        let mut topic_counts: Vec<TopicCount> = topic_narrators
            .iter()
            .map(|(label, counts)| TopicCount {
                label: label.clone(),
                hadith_count: counts.values().sum(),
                narrators: grouped_segments(Some(counts), &self.top_narrators),
            })
            .collect();
        topic_counts.sort_by(|left, right| {
            right
                .hadith_count
                .cmp(&left.hadith_count)
                .then_with(|| left.label.cmp(&right.label))
        });

        let mut surah_counts = count_map(surah_pairs);
        for item in &mut surah_counts {
            item.ayah_count = surah_ayahs.get(&item.name).map_or(0, HashSet::len);
            item.strong_ayah_count = surah_strong_ayahs.get(&item.name).map_or(0, HashSet::len);
            item.narrators = grouped_segments(surah_narrators.get(&item.name), &self.top_narrators);
        }
        surah_counts.sort_by(|left, right| {
            right
                .pair_count
                .cmp(&left.pair_count)
                .then_with(|| left.name.cmp(&right.name))
        });

        let mut strong_top_topics: Vec<(String, usize)> = strong_by_topic.into_iter().collect();
        strong_top_topics.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        strong_top_topics.truncate(3);

        let mut strong_narrator_rows: Vec<(String, usize, usize)> = strong_by_narrator
            .into_iter()
            .map(|(name, strong)| {
                let lex = strong_lex_by_narrator.get(&name).copied().unwrap_or(0);
                (name, strong, lex)
            })
            .collect();
        strong_narrator_rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        strong_narrator_rows.truncate(TOP_LEGEND_NARRATORS);

        let topic_surah_matrix: Vec<TopicSurahRow> = topic_counts
            .iter()
            .map(|t| {
                let counts = surah_counts
                    .iter()
                    .take(12)
                    .map(|s| {
                        surah_topic_pairs
                            .get(&(s.name.clone(), t.label.clone()))
                            .copied()
                            .unwrap_or(0)
                    })
                    .collect();
                TopicSurahRow {
                    topic_label: t.label.clone(),
                    counts,
                }
            })
            .collect();

        DashboardSummary {
            pair_count,
            hadith_count: hadiths_seen.len(),
            ayah_count: ayahs_seen.len(),
            strong_pair_count,
            strong_hadith_count: strong_hadiths.len(),
            strong_ayah_count: strong_ayahs.len(),
            strong_lex_count,
            strong_top_topics,
            strong_narrator_rows,
            topic_surah_matrix,
            surah_topic_total: surah_topic_pairs.len(),
            legend_narrators: self.summary.legend_narrators.clone(),
            narrator_counts: self.summary.narrator_counts.clone(),
            surah_counts,
            surah_filter_options: self.summary.surah_filter_options.clone(),
            surah_topic_counts: Vec::new(),
            topic_counts,
            kitab_topic_counts: Vec::new(),
            embedding_histogram,
            tfidf_histogram,
        }
    }

    fn matching(&self, query: &PairQuery) -> Vec<usize> {
        let search = query
            .search
            .trim()
            .chars()
            .take(160)
            .collect::<String>()
            .to_lowercase();
        let narrator = query.narrator.trim();
        let topic = query.topic.trim();
        let surah = query.surah.trim();
        let score_method = query.score_method.as_str();
        let min_score = if query.min_score.is_finite() {
            query.min_score.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let min_emb = if query.min_embedding.is_finite() {
            query.min_embedding.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let min_tfidf = if query.min_tfidf.is_finite() {
            query.min_tfidf.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.pairs
            .iter()
            .enumerate()
            .filter_map(|(index, pair)| {
                let hadith = &self.hadiths[pair.hadith];
                let ayah = &self.ayahs[pair.ayah];
                let exact_match = query.hadith_id.as_ref().is_none_or(|id| id == &hadith.id)
                    && query
                        .ayah_reference
                        .as_ref()
                        .is_none_or(|reference| reference == &ayah.reference);
                let narrator_match = narrator.is_empty() || hadith.narrator == narrator;
                let topic_match = topic.is_empty() || hadith.topic_label == topic;
                let surah_match = surah.is_empty() || ayah.surah_name == surah;
                let score_ok = Self::pair_matches_score(pair, score_method, min_score)
                    && pair.embedding >= min_emb
                    && pair.tfidf >= min_tfidf;
                let search_match = search.is_empty()
                    || hadith.search_text.contains(&search)
                    || ayah.search_text.contains(&search);
                (exact_match
                    && narrator_match
                    && topic_match
                    && surah_match
                    && score_ok
                    && search_match)
                    .then_some(index)
            })
            .collect()
    }

    fn graph(&self, query: &PairQuery) -> GraphData {
        let mut nodes = Vec::new();
        let mut edges = Vec::new();
        let mut hadiths = HashMap::new();
        let mut ayahs = HashMap::new();
        for index in self.matching(query) {
            let pair = &self.pairs[index];
            let h = *hadiths.entry(pair.hadith).or_insert_with(|| {
                let h = &self.hadiths[pair.hadith];
                let id = nodes.len() as u32;
                nodes.push(Node {
                    hadith: true,
                    reference: h.id.clone(),
                    label: format!("Hadis {} · {}", h.id, h.narrator),
                });
                id
            });
            let a = *ayahs.entry(pair.ayah).or_insert_with(|| {
                let a = &self.ayahs[pair.ayah];
                let id = nodes.len() as u32;
                nodes.push(Node {
                    hadith: false,
                    reference: a.reference.clone(),
                    label: format!("{} {}", a.surah_name, a.reference),
                });
                id
            });
            edges.push(h);
            edges.push(a);
        }
        GraphData { nodes, edges }
    }

    fn graph_node(
        &self,
        query: &PairQuery,
        hadith: bool,
        reference: &str,
    ) -> Result<NodeDetail, String> {
        let mut info = None;
        let mut links = Vec::new();
        for index in self.matching(query) {
            let pair = &self.pairs[index];
            let h = &self.hadiths[pair.hadith];
            let a = &self.ayahs[pair.ayah];
            if hadith && h.id == reference {
                info.get_or_insert_with(|| {
                    (
                        format!("Hadis {} · {}", h.id, h.narrator),
                        h.matn.clone(),
                        h.arabic.clone(),
                    )
                });
                links.push(NodeLink {
                    hadith: false,
                    reference: a.reference.clone(),
                    label: format!("{} {}", a.surah_name, a.reference),
                    text: a.translation.clone(),
                    embedding: pair.embedding,
                    tfidf: pair.tfidf,
                    subtitle: None,
                });
            } else if !hadith && a.reference == reference {
                info.get_or_insert_with(|| {
                    (
                        format!("{} {}", a.surah_name, a.reference),
                        a.translation.clone(),
                        String::new(),
                    )
                });
                links.push(NodeLink {
                    hadith: true,
                    reference: h.id.clone(),
                    label: format!("Hadis {} · {}", h.id, h.narrator),
                    text: h.matn.clone(),
                    embedding: pair.embedding,
                    tfidf: pair.tfidf,
                    subtitle: None,
                });
            }
        }
        let Some((label, text, arabic)) = info else {
            return Err("Titik tidak ditemukan dalam filter ini.".to_owned());
        };
        Ok(NodeDetail {
            label,
            text,
            arabic,
            links,
        })
    }

    fn graph_preview(&self, hadith: bool, reference: &str) -> Option<(String, String)> {
        let clip = |text: &str| {
            let trimmed = text.trim();
            let mut chars = trimmed.chars();
            let head: String = chars.by_ref().take(260).collect();
            if chars.next().is_some() {
                format!("{}…", head.trim_end())
            } else {
                head
            }
        };
        if hadith {
            self.hadiths
                .iter()
                .find(|h| h.id == reference)
                .map(|h| (format!("Hadis {} · {}", h.id, h.narrator), clip(&h.matn)))
        } else {
            self.ayahs
                .iter()
                .find(|a| a.reference == reference)
                .map(|a| {
                    (
                        format!("{} {}", a.surah_name, a.reference),
                        clip(&a.translation),
                    )
                })
        }
    }

    fn query(&self, mut query: PairQuery) -> PairPage {
        query.page_size = query.page_size.clamp(1, 100);
        query.page = query.page.max(1);
        let mut matching = self.matching(&query);
        if let Some((column, direction)) = query.sort_by {
            matching.sort_by(|&a, &b| {
                let (l, r) = (&self.pairs[a], &self.pairs[b]);
                let order = match column {
                    Column::Hadith => self.hadiths[l.hadith]
                        .number
                        .cmp(&self.hadiths[r.hadith].number),
                    Column::Topic => self.hadiths[l.hadith]
                        .topic_label
                        .cmp(&self.hadiths[r.hadith].topic_label),
                    Column::Ayah => self.ayahs[l.ayah].number.cmp(&self.ayahs[r.ayah].number),
                    Column::Narrator => self.hadiths[l.hadith]
                        .narrator
                        .cmp(&self.hadiths[r.hadith].narrator),
                    Column::Embedding => l.embedding.total_cmp(&r.embedding),
                    Column::Tfidf => l.tfidf.total_cmp(&r.tfidf),
                    Column::EmbeddingExcess => l.embedding_excess.total_cmp(&r.embedding_excess),
                    Column::TfidfExcess => l.tfidf_excess.total_cmp(&r.tfidf_excess),
                };
                if direction == Direction::Desc {
                    order.reverse()
                } else {
                    order
                }
            });
        }

        let total_rows = matching.len();
        let total_pages = total_rows.div_ceil(query.page_size).max(1);
        let page = query.page.min(total_pages);
        let start = page.saturating_sub(1).saturating_mul(query.page_size);
        let rows = matching
            .into_iter()
            .skip(start)
            .take(query.page_size)
            .map(|index| {
                let pair = &self.pairs[index];
                let hadith = &self.hadiths[pair.hadith];
                let ayah = &self.ayahs[pair.ayah];
                PairRow {
                    hadith_id: hadith.id.clone(),
                    topic_id: pair.topic_id,
                    narrator: hadith.narrator.clone(),
                    surah_number: ayah.number.0,
                    ayah_number: ayah.number.1,
                    hadith_arabic: hadith.arabic.clone(),
                    hadith_matn: hadith.matn.clone(),
                    ayah_reference: ayah.reference.clone(),
                    surah_name: ayah.surah_name.clone(),
                    ayah_translation: ayah.translation.clone(),
                    quran_arabic: ayah.arabic.clone(),
                    topic_label: hadith.topic_label.clone(),
                    embedding_similarity: pair.embedding,
                    tfidf_similarity: pair.tfidf,
                    embedding_excess: pair.embedding_excess,
                    tfidf_excess: pair.tfidf_excess,
                }
            })
            .collect();

        PairPage {
            rows,
            total_rows,
            page,
            page_size: query.page_size,
            total_pages,
        }
    }
}

pub async fn summary() -> Result<DashboardSummary, String> {
    let ds = QURAN_STORE.get_or_load(build_dataset).await?;
    Ok(ds.summary.clone())
}

pub async fn filtered_summary(query: PairQuery) -> Result<DashboardSummary, String> {
    let ds = QURAN_STORE.get_or_load(build_dataset).await?;
    Ok(ds.filtered_summary(&query))
}

pub async fn topic_breakdown(filter: &ScoreFilter) -> Result<TopicBreakdown, String> {
    let ds = QURAN_STORE.get_or_load(build_dataset).await?;
    Ok(ds.topic_breakdown(filter))
}

pub async fn surah_breakdown(filter: &ScoreFilter) -> Result<SurahBreakdown, String> {
    let ds = QURAN_STORE.get_or_load(build_dataset).await?;
    Ok(ds.surah_breakdown(filter))
}

pub async fn query_pairs(query: PairQuery) -> Result<PairPage, String> {
    let ds = QURAN_STORE.get_or_load(build_dataset).await?;
    Ok(ds.query(query))
}

pub async fn query_graph(query: PairQuery) -> Result<GraphData, String> {
    let ds = QURAN_STORE.get_or_load(build_dataset).await?;
    Ok(ds.graph(&query))
}

pub async fn query_graph_node(
    query: PairQuery,
    hadith: bool,
    reference: String,
) -> Result<NodeDetail, String> {
    let ds = QURAN_STORE.get_or_load(build_dataset).await?;
    ds.graph_node(&query, hadith, &reference)
}

pub fn preview_cached(hadith: bool, reference: &str) -> Option<(String, String)> {
    QURAN_STORE.try_get()?.graph_preview(hadith, reference)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_exported_quran_hadith_and_preserves_cross_filtering() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let raw_text = std::fs::read_to_string(base.join("data/quran_hadith.json")).unwrap();
        let raw: RawQuranHadithExport = serde_json::from_str(&raw_text).unwrap();
        let ds = build_dataset(raw).unwrap();

        assert_eq!(ds.summary.pair_count, 2_817);
        assert_eq!(ds.summary.hadith_count, 719);
        assert_eq!(ds.summary.ayah_count, 793);
        assert_eq!(ds.summary.topic_counts.len(), 6);
        assert_eq!(ds.summary.surah_counts.len(), 93);

        let page = ds.query(PairQuery {
            min_embedding: 0.80,
            min_tfidf: 0.10,
            ..PairQuery::default()
        });
        assert_eq!(page.total_rows, 134);

        let narrator = ds.summary.narrator_counts[0].name.clone();
        let cross = ds.filtered_summary(&PairQuery {
            narrator,
            topic: ds.summary.topic_counts[0].label.clone(),
            surah: ds.summary.surah_counts[0].name.clone(),
            ..PairQuery::default()
        });
        assert!(cross.strong_narrator_rows.len() > 1);
        assert!(cross.topic_counts.len() > 1);
        assert!(cross.surah_counts.len() > 1);
        assert!(cross.topic_counts[0].narrators.len() > 1);
        assert!(cross.surah_counts[0].narrators.len() > 1);
    }
}
