# algods

Учебный монорепозиторий для изучения алгоритмов, структур данных и паттернов на Rust и TypeScript (через Bun).

- Rust workspace: `rs/`
- TypeScript workspace (Bun): `ts/`
- Задачи: `problems/`
- Документация: `docs/`
- Скрипты: `scripts/`

Быстрый старт:

- Rust: `cargo test --workspace` из каталога `rs/`
- TS: `bun test` из каталога `ts/`
- Бенчмарки: `cargo bench -p bench` и `bun run bench` в `ts/packages/bench`

Утилита генерации задач:

```bash
bun run scripts/new-problem.ts <topic> <name>
```

Пример: `bun run scripts/new-problem.ts arrays two-sum` создаст каркасы в `problems/`, `rs/crates/algo`, `ts/packages/algo`.
