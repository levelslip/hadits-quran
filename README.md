# hadits-quran

Static Leptos 0.8 CSR frontend for exploring **Shahih Al-Bukhari** cross-narrator clusters and **Qur'an–Hadith** similarity, bundled with `trunk-rs` (`trunk 0.22.2`) and hosted on Vercel (`https://hadits-quran.vercel.app`).

## Local Build & Preview

```bash
mise exec trunk-rs@0.22.2 -- trunk build --release
mise exec trunk-rs@0.22.2 -- trunk serve --port 4173
```

## Tests

```bash
cargo fmt --check
cargo test
cargo clippy --target wasm32-unknown-unknown --all-targets -- -D warnings
```

## Deploy to Vercel (Prebuilt Output v3)

```bash
mise exec trunk-rs@0.22.2 -- trunk build --release
mkdir -p .vercel/output/static && cp -R dist/. .vercel/output/static/
cat > .vercel/output/config.json <<'EOF'
{
  "version": 3,
  "routes": [
    { "handle": "filesystem" },
    { "src": "/(.*)", "dest": "/index.html" }
  ]
}
EOF
vercel deploy --prebuilt --prod --yes --archive=tgz
```
