# Движок отрисовки

Рисует игру через WebGPU. Написан на Rust поверх [wgpu](https://wgpu.rs), в браузер попадает как wasm.

- `engine` держит видеокарту: буферы, картинки, шейдеры, состояния. Каждый кадр получает от страницы один список команд и отправляет его.
- `translate` переводит шейдеры игры с GLSL на WGSL. Работает в отдельном воркере, чтобы игра не замирала.

Вторая половина на TypeScript: `client/src/engine/page/gpu/`. Она обходит сцену, собирает список команд и загружает изменившиеся данные. Сцена, сетки и материалы описаны классами three.js, но рисует их только этот движок.

## Сборка

Движок собирается вместе с игрой: `npm run build` в `client/` кладёт его в `dist/engine-<отпечаток>/`.

Нужны Rust с целью `wasm32-unknown-unknown` и `wasm-bindgen-cli` той версии, что в `Cargo.lock`:

    rustup target add wasm32-unknown-unknown
    cargo install wasm-bindgen-cli --locked --version 0.2.132

При смене версии поправьте её и в `.github/workflows/pages.yml`.

## Проверки

    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test

Их же запускает `npm run verify`.
