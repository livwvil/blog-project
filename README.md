Онлайн-курс Яндекс Практикум Rust для действующих разработчиков: переход с Python, С++ или C 21.12.2026.

Проект модуля 3. Асинхронные веб-приложения и CLI-инструменты на Rust.

# blog-project

Блог с публичным чтением постов и публикацией после входа. Редактировать и удалять пост может только его автор.

## Архитектура

```mermaid
flowchart LR
    CLI["blog-cli<br/>Командный интерфейс"] --> CLIENT["blog-client<br/>Клиентская библиотека"]
    CLIENT -->|HTTP или gRPC| SERVER["blog-server<br/>API, аутентификация и операции с постами"]
    WASM["blog-wasm<br/>Фронтенд в браузере"] -->|HTTP| SERVER
    PROTO["blog-proto<br/>Общая схема и типы gRPC"] --> CLIENT
    PROTO --> SERVER
    SERVER -->|SQLx| DB[(PostgreSQL)]
```

## Подготовка

Понадобятся стабильный Rust с Cargo, Docker с Compose, компилятор Protocol Buffers (`protoc` в `PATH`), OpenSSL, Python 3 и `curl`. Для сборки фронтенда установите [wasm-pack](https://wasm-bindgen.github.io/wasm-pack/book/commands/build.html).

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --locked
```

Создайте `blog-server/.env` по образцу [blog-server/.env.example](blog-server/.env.example). Сгенерируйте секрет JWT командой `openssl rand -hex 32` и подставьте результат в этот файл.

## Сборка и запуск

1. Из корня репозитория запустите PostgreSQL через предоставленный [Docker Compose](docker-compose.yml).

   ```sh
   docker compose up -d --wait postgres
   ```

2. Соберите сервер и запустите его из каталога `blog-server`.

   ```sh
   cargo build --locked -p blog-server
   cd blog-server
   cargo run --locked
   ```

   Сервер применит миграции при запуске. HTTP доступен на `localhost:8080`, gRPC — на `localhost:50051`.

3. В другом терминале из корня репозитория соберите клиентскую библиотеку и CLI. Библиотека используется через `BlogClient` в CLI.

   ```sh
   cargo build --locked -p blog-client -p blog-cli
   cargo run --locked -p blog-cli -- --help
   ```

4. Из корня репозитория соберите WASM и запустите HTTP-сервер для фронтенда. Откройте <http://127.0.0.1:8000>.

   ```sh
   wasm-pack build blog-wasm --target web
   python3 -m http.server 8000 --bind 127.0.0.1
   ```

   В Windows для запуска HTTP-сервера можно использовать `py -3` вместо `python3`.

## Примеры использования

**HTTP.** Запросите первую страницу постов без авторизации.

```sh
curl 'http://localhost:8080/api/posts?limit=10&offset=0'
```

**CLI.** Зарегистрируйтесь, создайте пост по gRPC, затем прочитайте, обновите и удалите его по HTTP. Подставьте вместо `ID` номер, выведенный командой `create`.

```sh
cargo run --locked -p blog-cli -- register --username demo --email demo@example.com --password demo-pass-123
cargo run --locked -p blog-cli -- create --grpc --title "Первый пост" --content "Текст поста"
cargo run --locked -p blog-cli -- get --id ID
cargo run --locked -p blog-cli -- update --id ID --title "Новый заголовок"
cargo run --locked -p blog-cli -- delete --id ID
```

**Браузер.** Откройте страницу и просмотрите список постов. Войдите под учётной записью из примера CLI или зарегистрируйте новую. Опубликуйте пост, нажмите на его заголовок для редактирования, сохраните изменения и удалите пост.
