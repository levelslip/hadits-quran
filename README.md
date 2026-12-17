# hadits-quran

Static Leptos 0.8 CSR frontend for exploring **Shahih Al-Bukhari** cross-narrator clusters and **Qur'an–Hadith** similarity, bundled with `trunk` (`trunk-rs`) for Vercel static hosting.

## Local Build & Preview

```bash
~/.local/share/mise/installs/trunk-rs/0.22.2/trunk build --release
~/.local/share/mise/installs/trunk-rs/0.22.2/trunk serve --port 4173
```

## Tests

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
```

## Deploy to Vercel

```bash
vercel deploy dist --prod --yes
```
