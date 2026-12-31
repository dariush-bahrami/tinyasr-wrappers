# Vendored `dkaraush/tinyasr` Source Subset

- **Upstream:** https://github.com/dkaraush/tinyasr
- **Commit:** `c2e03f26442ab2e4b9e14c3919a85eede2f86d84`
- **License:** Apache-2.0 (see `LICENSE`)
- **Included:** `Cargo.toml`, `LICENSE`, `src/`, `include/` (excludes ~1.3 GiB `models/` and `web/`).

## Updating

Use a partial clone with sparse checkout at the target commit SHA:

```bash
git clone --filter=blob:none --no-checkout --depth 1 https://github.com/dkaraush/tinyasr.git /tmp/tinyasr
cd /tmp/tinyasr
git fetch --depth 1 origin <COMMIT_SHA>
git sparse-checkout init --no-cone
printf '/Cargo.toml\n/Cargo.lock\n/LICENSE\n/src/\n/include/\n' > .git/info/sparse-checkout
git checkout <COMMIT_SHA>
```

Copy `Cargo.toml`, `LICENSE`, `src/`, and `include/` into `vendor/tinyasr/` and update this file and `specs/tech-stack.md` in the same commit.
