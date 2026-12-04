# dice-rs

dice-rs is a random number generator written in Rust: a library and a `dice-rs` command line. The
project is at its beginning; the library has no public API yet.

```console
cargo run -- --help
cargo run -- --version
```

## Documentation

The project website is built with [ProperDocs](https://properdocs.org), and
[cpdocs](https://github.com/ambhora/cpdocs) mounts the versioned API reference into it. cpdocs reads
rustdoc JSON, which needs the nightly toolchain: `rustup toolchain install nightly`.

The Python tools are listed in `pyproject.toml`, and `uv run` installs them on first use.

```console
uv run properdocs serve     # the website with the API of the working tree
uv run properdocs build     # the website with the versions in docs/cpdocs.yml, into build/site
```
