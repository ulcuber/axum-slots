This is addon for <https://github.com/ulcuber/laravel-slots> to increase performance and move Laravel to failover

Supposed to be used with <https://github.com/ulcuber/laravel-passport-introspection>

# Run

Copy `.env.example` to `.env` and configure

```bash
cargo run --release
```

It will serve on `http://localhost:8081` this routes:

- `/slots/availability`

# Dev

```toml
[dependencies]
laravel-passport-introspection = { path = "../laravel-passport-introspection" }
```

# Cache tuning

```bash
cat /sys/kernel/mm/transparent_hugepage/enabled
echo never | sudo tee /sys/kernel/mm/transparent_hugepage/enabled
```

Check cores: `nproc`

`/`:

`2/3`, `6/8` is recommended

```conf
io-theads 4
```

Check `valkey-benchmark` or `valkey-benchmark --threads`
