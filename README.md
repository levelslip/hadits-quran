# Hadits Mining (*Shahih Al-Bukhari* & Al-Qur'an)

Pipeline analisis korpus *Shahih Al-Bukhari* (`7.008` hadis Indonesia–Arab) hingga pemetaan kemiripan ayat Al-Qur'an, disertai dashboard web statis (`https://hadits-quran.vercel.app`). Seluruh perhitungan inti dijalankan di dalam tiga notebook mandiri di `notebooks/`.

## Pipeline Notebook (`notebooks/`)

| Tahap | Notebook | Metode & Cakupan | Keluaran Web (`data/*.json`) |
| :--- | :--- | :--- | :--- |
| **1. Sanad & Matn** | [`01_sanad_matn_praktikum.ipynb`](notebooks/01_sanad_matn_praktikum.ipynb) | Validasi & klasifikasi pola korpus (`7.008` hadis); pemisahan sanad–matn (Model 1 baseline, Model 2 aturan berlapis, Model 3 boundary reranker beraturan); normalisasi perawi puncak; pemeriksaan konsistensi struktural; peringkat perawi. | Termasuk dalam `hadith_summary.json` & `hadith_edges.json` |
| **2. Majelis & Topik** | [`02_topik_modelling_majelis.ipynb`](notebooks/02_topik_modelling_majelis.ipynb) | Kohor Top-5 perawi puncak (`3.648` hadis: Abu Hurairah `972`, Aisyah `766`, Anas bin Malik `745`, Ibnu Umar `601`, Ibnu Abbas `564`); BERT embedding & cosine per blok pada **Apple Silicon MPS** (tanpa CPU/CUDA fallback) + TF-IDF baseline; graf lintas-perawi `> 0,80` (`121.669` sisi, `2.359` hadis); seleksi topik LDA (`K=2–20`) berdasar rerata peringkat persentil NPMI & ARI antar-seed. | `data/hadith_summary.json` (`23K`), `data/hadith_edges.json` (`6.3M`) |
| **3. Qur'an–Hadis** | [`03_quran_hadith_similarity.ipynb`](notebooks/03_quran_hadith_similarity.ipynb) | Pencocokan seluruh ayat Al-Qur'an terhadap matan bertopik kohor Top-5 menggunakan BERT cosine (**MPS** wajib) + TF-IDF baseline; kandidat empiris (`2.817` pasangan, `719` hadis, `793` ayat). | `data/quran_hadith.json` (`2.3M`) |

### Kaidah Metodologi
- **Model 3** adalah pemeringkat deterministik kandidat batas Model 1/2, bukan model terlatih independen.
- Tidak ada label gold independen untuk batas matn; pemeriksaan rentang sumber, urutan sanad, indikator struktural, dan kesepakatan antarmodel mengukur konsistensi, bukan akurasi.
- Seleksi jumlah topik LDA (`K=2–20`) memakai rerata peringkat persentil berbobot sama dari NPMI tingkat dokumen dan kestabilan ARI antar-seed (seri memilih `K` lebih kecil); perplexity hanya sebagai diagnostik dan label diturunkan lokal dari kata kunci LDA.

---

## Dashboard Web & Deploy (`src/`, `dist/`)

Frontend statis berbasis **Leptos 0.8 CSR** membaca `data/*.json` langsung di browser dan dibundel dengan `trunk-rs@0.22.2`:

```bash
cargo test                                                     # Uji store JSON & logika filter
mise exec trunk-rs@0.22.2 -- trunk build --release             # Build dist/ (WASM 1.0M)
vercel deploy --prebuilt --prod --yes --archive=tgz            # Deploy .vercel/output ke Vercel
```
