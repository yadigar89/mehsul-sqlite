# Mehsul SQLite

A product list command line tool written in Rust with clap and SQLite.

[![Rust](https://github.com/yadigar89/mehsul-sqlite/actions/workflows/rust.yml/badge.svg)](https://github.com/yadigar89/mehsul-sqlite/actions)

## Commands

- `elave` : adds a product
- `siyahi` : lists all products
- `sil` : deletes a product by name
- `deyis` : changes the price of a product

## How to run

```
cargo run -- elave --ad Alma --qiymet 1.5
cargo run -- siyahi
```

The database file `mehsullar.db` is created automatically.