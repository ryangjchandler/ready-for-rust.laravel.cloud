# Ready for Laravel Rust

A directory of packages built for [Laravel Rust](https://laravel.com/rust).

The site finds every crate on [crates.io](https://crates.io) that depends on `laravel-rust`, tags it by what it does, and makes the list searchable. A scheduled job refreshes the index every two hours.

The site itself is a Laravel Rust app, with React, Inertia and server-side rendering.

## Running locally

You need Rust, Node.js and PostgreSQL.

```bash
cp .env.example .env    # then set the DB_* values and SEARCH_ENGINE=lexicon
npm install
cargo run -- migrate
cargo run -- packages:sync   # pulls crates from crates.io, takes a few minutes
npm run dev
```

Pass `--fresh` to `packages:sync` to fetch every crate again and redo all tags.

Search runs on [Lexicon](https://github.com/ryangjchandler/laravel-lexicon), which keeps its index on the default storage disk. `packages:sync` keeps the index up to date. To rebuild it from the database, run `cargo run -- search:import Package`. Lexicon's dashboard lives at `/lexicon`. It's open locally, and elsewhere it asks for the password in `LEXICON_DASHBOARD_PASSWORD`.

The Open Graph image lives in `resources/og/og-image.html`. Run `npm run og-image` to regenerate `public/og-image.png` after changing it.

## Contributing

Issues and pull requests are welcome. Missing a crate, or one is tagged wrong? Open an issue.

Tags are assigned from a list of terms in `src/support/tags.rs`. To add a tag or tune what it matches, edit that list and run `cargo run -- packages:sync --fresh` to see the result.

Before opening a pull request, make sure these pass:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run check
```

## License

MIT. See [LICENSE.md](LICENSE.md).
