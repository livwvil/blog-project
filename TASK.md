# Проект модуля 3

Поздравляем, вы прошли все уроки третьего модуля! Вы изучили работу с HTTP-серверами через actix-web, настройку gRPC через tonic, взаимодействие с PostgreSQL через sqlx, обработку ошибок и логирование через tracing, реализацию JWT-аутентификации для защиты API. А также умеете собирать WASM-фронты и билдить CLI-приложения!

Самое время применить эти знания на практике и выполнить проект — он максимально приближен к реальным задачам Rust-разработчика.

В этом проекте вы создадите полноценную систему блога, которая объединяет все изученные технологии: веб-сервер с HTTP и gRPC API, клиентскую библиотеку, CLI-инструмент и WASM-фронтенд. Система включает регистрацию и аутентификацию пользователей через JWT-токены, что позволяет защитить операции создания, редактирования и удаления постов; просмотр списка и отдельных постов — без входа.

**Плановое время на выполнение:** 15 часов, включая время на оформление и тестирование.

Здесь вы найдёте описание заданий и форму, в которую нужно отправить своё решение. Она появится после нажатия на кнопку «Сдать работу» в конце страницы.

Уверены, что вы со всем справитесь. Желаем успехов!

## Что конкретно нужно сделать?

## Задание

Вам предстоит написать четыре крейта в одном Cargo workspace:

- веб-сервер с HTTP и gRPC API,
- клиентскую библиотеку,
- CLI-клиент и WASM-фронтенд.

Задача по факту является реальной разработкой. Этот проект вы при желании можете повесить на домен и иметь свой личный блог с регистрацией юзеров, защитой JWT и безопасным хранением в БД.

Структура проекта должна быть такой:

```javascript
blog-project/
├── Cargo.toml              # Workspace конфигурация
├── README.md               # Описание проекта, инструкции по запуску
├── blog-server/            # Крейт 1: Веб-сервер блога
│   ├── Cargo.toml
│   ├── build.rs
│   ├── proto/
│   │   └── blog.proto
│   └── src/
│       ├── main.rs
│       ├── server.rs
│       ├── handlers.rs
│       ├── domain/
│       ├── application/
│       ├── data/
│       └── infrastructure/
├── blog-client/            # Крейт 2: Библиотека клиента
│   ├── Cargo.toml
│   ├── build.rs            # Путь к blog-server/proto/blog.proto (один файл схемы, без копии)
│   └── src/
│       ├── lib.rs
│       ├── http_client.rs
│       └── grpc_client.rs
├── blog-cli/               # Крейт 3: CLI-клиент
│   ├── Cargo.toml
│   └── src/
│       └── main.rs
└── blog-wasm/              # Крейт 4: WASM фронтенд
    ├── Cargo.toml
    └── src/
        └── lib.rs
```

По желанию реализуйте крейт `blog-proto`. Чтобы сервер и клиент не ссылались друг на друга через относительный путь к `.proto`, можно добавить пятый член workspace: библиотеку `blog-proto` с единственным файлом `proto/blog.proto`, `build.rs` и публичным реэкспортом сгенерированных типов (паттерн из [документации tonic](https://github.com/hyperium/tonic) для отдельного proto-крейта). Тогда в корневом `Cargo.toml` перечисляют пять членов (`blog-proto` первым или рядом с сервером), а `blog-server` и `blog-client` подключают `blog-proto = { path = "../blog-proto" }` и не дублируют схему. Но для сдачи задания достаточно варианта с одним файлом в `blog-server/proto/` и путём из `blog-client/build.rs`, как в дереве выше.

## Пошаговое выполнение

### Шаг 1. Создание workspace и базовой структуры

Первым делом вам нужно создать новый репозиторий на Гитхабе. Инициализируйте проект — подключите его к удалённому репозиторию. Далее настройте воркспейс для крейтов в основном Cargo.toml. Настройте в крейте WASM crate-type в локальном Cargo.toml. Проработайте .gitignore. Создайте все необходимые папки из структуры проекта.

#### Подсказки к шагу 1

##### Подсказки к шагу 1

1. Создайте новый репозиторий на GitHub и клонируйте его локально. Или же Cargo init.
2. Создайте Cargo workspace в корне проекта:
   - Создайте Cargo.toml с конфигурацией workspace.
   - Укажите четыре члена workspace: blog-server, blog-client, blog-cli, blog-wasm (если делаете `blog-proto` — пять членов, включая его).
   - Настройте общие зависимости в `[workspace.dependencies]` для переиспользования между крейтами.

3. Создайте четыре крейта:
   - blog-client — библиотека (cargo new --lib),
   - blog-server — бинарный крейт (cargo new),
   - blog-cli — бинарный крейт (cargo new),
   - blog-wasm — библиотека для WASM (cargo new --lib).

4. Настройте blog-wasm для компиляции в WebAssembly:
   - В blog-wasm/Cargo.toml укажите `crate-type = \["cdylib"\]` в секции \[lib\].
   - Если используемый фреймворк (например, `wasm-pack`, `cargo leptos`, `trunk`) поддерживает создание шаблонов, можно сгенерировать стартовый package и затем адаптировать его под структуру задания.

5. Создайте необходимые папки:
   - blog-server/migrations/ — для SQL-миграций.
   - blog-server/proto/ — для Protocol Buffers схемы (или только `blog-proto/proto/`, если выбрали отдельный крейт со схемой).
   - В blog-client не храните вторую копию `blog.proto`: либо в `build.rs` — путь к единому файлу (`../blog-server/proto/blog.proto` или `../blog-proto/proto/blog.proto`) и `cargo:rerun-if-changed` на него; либо зависимость на `blog-proto` и типы только из этого крейта (без своего каталога `proto/`).

6. Настройте .gitignore: добавьте target/, .env, .blog_token, Cargo.lock и другие артефакты сборки.

### Шаг 2. Определение protobuf-схемы

В файле .proto сервера, работающего на gRPC:

- Определите методы аутентификации (Логин+регистрация) и операции с постами (`CreatePost, GetPost, UpdatePost, DeletePost, ListPosts`).
- Определите `message` типы.
- Создайте один физический файл схемы без копий: либо `blog-server/proto/blog.proto` с путём из `blog-client/build.rs`, либо (по желанию) `blog-proto/proto/blog.proto` и зависимость `blog-proto` у сервера и клиента.
- Настройте `build.rs` и `cargo:rerun-if-changed` на используемый `.proto` (в нужных крейтах — по выбранному варианту).

#### Подсказки к шагу 2

##### Подсказки к шагу 2

Создайте файл `blog.proto` в выбранном месте (по умолчанию `blog-server/proto/blog.proto`; при варианте с отдельным крейтом — в `blog-proto/proto/blog.proto`) с определением gRPC-сервиса:

- Определите service BlogService с методами для аутентификации (`Register, Login`) и CRUD-операций с постами (`CreatePost, GetPost, UpdatePost, DeletePost, ListPosts`).
- Определите все необходимые message типы: `RegisterRequest, LoginRequest, AuthResponse, User, CreatePostRequest, Post, PostResponse` и другие.
- Используйте синтаксис proto3.

Не дублируйте `blog.proto` в каталоге клиента: в `blog-client/build.rs` задайте путь к единому файлу — по умолчанию `../blog-server/proto/blog.proto`. При крейте `blog-proto` — `../blog-proto/proto/blog.proto`, или подключайте только `blog-proto` как зависимость. Во всех случаях укажите `rerun-if-changed` на фактический путь к `.proto`.

Настройте build.rs в обоих крейтах (blog-server и blog-client):

- Используйте tonic-build для генерации Rust кода из proto-файлов.
- В сервере включите генерацию и сервера, и клиента.
- В клиенте включите только генерацию клиента.
- Добавьте `cargo:rerun-if-changed` с фактическим путём к используемому `.proto`. У сервера это может быть `proto/blog.proto`, у клиента — путь к тому же файлу в `blog-server`.

### Шаг 3. Реализация веб-сервера (blog-server)

Время реализовать приложение, которое будет выполнять роль сервера блога. Тут вы будете держать HTTP API и gRPC API. По сути, это и есть ваш бэкенд. Сюда будут входить миграции, работа с БД через sqlx, Middleware, и безопасность.

**Требования:**

- HTTP API на порте **8080** (`actix-web`).
- gRPC API на порте 50051 (`tonic)`.
- Хранение данных в PostgreSQL через `sqlx`.
- Миграции для создания таблиц users и posts (используйте `BIGSERIAL/BIGINT` для ID, чтобы соответствовать Rust `i64`).
- JWT-аутентификация для защиты операций создания, редактирования и удаления постов.
- Обработка ошибок через кастомные типы ошибок (`thiserror`).
- Логирование через `tracing`.
- CORS настроен для работы с WASM-фронтендом.

**Настройка зависимостей.** Добавьте в blog-server/Cargo.toml необходимые зависимости:

- HTTP-сервер: `actix-web, actix-web-httpauth, actix-cors`.
- gRPC: `tonic, tonic-build (в build-dependencies), prost, prost-types`.
- База данных: `sqlx` с features для PostgreSQL, `dotenvy` для переменных окружения.
- JWT и безопасность: `jsonwebtoken, argon2` для хеширования паролей.
- Утилиты: `serde, serde_json, chrono, anyhow, thiserror, tracing, tracing-subscriber`.
- Используйте workspace-зависимости, где возможно.

**Структура проекта.** Используйте clean architecture из предыдущих уроков:

```javascript
blog-server/
├── Cargo.toml
├── build.rs
├── migrations/
│   ├── 20250101000001_create_users.sql
│   └── 20250101000002_create_posts.sql
├── proto/
│   └── blog.proto
└── src/
    ├── main.rs
    ├── domain/
    │   ├── mod.rs
    │   ├── post.rs          # Доменная модель Post
    │   ├── user.rs          # Доменная модель User
    │   └── error.rs         # Доменные ошибки
    ├── application/
    │   ├── mod.rs
    │   ├── auth_service.rs  # Сервис аутентификации
    │   └── blog_service.rs  # Бизнес-логика блога
    ├── data/
    │   ├── mod.rs
    │   ├── user_repository.rs  # Репозиторий пользователей
    │   └── post_repository.rs  # Репозиторий постов
    ├── infrastructure/
    │   ├── mod.rs
    │   ├── database.rs      # Подключение к БД
    │   ├── jwt.rs          # Работа с JWT токенами
    │   └── logging.rs       # Настройка tracing
    └── presentation/
        ├── mod.rs
        ├── middleware.rs    # JWT middleware для actix-web
        ├── http_handlers.rs  # HTTP handlers для actix-web
        └── grpc_service.rs  # gRPC сервис для tonic
```

**Доменные модели.** Создайте доменные модели в src/domain/:

- В user.rs определите структуры:
  - User — пользователь с полями: `id, username, email, password_hash, created_at`.
  - Структуры для запросов: регистрация (`username, email, password`) и вход (`username, password`).
  - Используйте serde для сериализации/десериализации.

- В post.rs определите структуры:
  - Post — пост с полями: `id, title, content, author_id, created_at, updated_at`.
  - Структуры для запросов: создание (`title, content`) и обновление (`title, content`).
  - Реализуйте метод new для создания нового поста.

- В error.rs определите кастомные типы ошибок через `thiserror`:
  - `UserNotFound, UserAlreadyExists, InvalidCredentials`.
  - `PostNotFound, Forbidden` (для случаев, когда пользователь пытается изменить чужой пост).
  - Другие необходимые ошибки.

**Миграции:**

1. Создайте файл blog-server/migrations/20250101000001_create_users.sql:
   - Создайте таблицу `users` с полями: `id (BIGSERIAL PRIMARY KEY), username (VARCHAR, UNIQUE), email (VARCHAR, UNIQUE), password_hash (VARCHAR), created_at (TIMESTAMP WITH TIME ZONE)`.
   - Добавьте индексы на `username` и `email` для быстрого поиска.

2. Создайте файл blog-server/migrations/20250101000002_create_posts.sql:
   - Создайте таблицу `posts` с полями: `id (BIGSERIAL PRIMARY KEY), title (VARCHAR), content (TEXT), author_id (BIGINT, FOREIGN KEY на users.id), created_at, updated_at (TIMESTAMP WITH TIME ZONE)`.
   - Добавьте внешний ключ на `users(id)` с `ON DELETE CASCADE`.
   - Добавьте индексы на `created_at` и `author_id`.

3. Настройте автоматическое применение миграций:
   - В src/infrastructure/database.rs создайте функцию для подключения к БД (`connection pool`).
   - Создайте функцию для применения миграций через `sqlx::migrate!()` макрос.
   - Вызовите эти функции в main.rs при старте сервера.

**Настройка build.rs для gRPC.** Создайте blog-server/build.rs:

- Используйте `tonic_build::configure()` для настройки генерации кода.
- Включите генерацию сервера и клиента (`.build_server(true).build_client(true)`).
- Укажите путь к proto-файлу и директорию с proto-файлами.
- Добавьте println!("`cargo:rerun-if-changed=proto/blog.proto`") для автоматической пересборки при изменении proto-файла.

**JWT-аутентификация.** Реализуйте модуль для работы с JWT-токенами в src/infrastructure/jwt.rs:

1. Определите структуру `Claims` с полями: `user_id, username, exp (время истечения)`.
2. Создайте структуру `JwtService` с полями для `encoding` и `decoding` ключей.
3. Реализуйте методы:
   - `new(secret: &str)` — создание сервиса из секретного ключа.
   - `generate_token(user_id, username)` — генерация JWT-токена с временем жизни 24 часа.
   - `verify_token(token)` — проверка и декодирование токена.

4. Используйте библиотеку `jsonwebtoken` для работы с токенами.

**Настройка подключения к БД.** Создайте src/infrastructure/database.rs:

1. Реализуйте функцию `create_pool(database_url)`:
   - Создайте `connection pool` через `PgPoolOptions`.
   - Настройте максимальное количество соединений (например, 5).
   - Верните `PgPool`.

2. Реализуйте функцию `run_migrations(pool)`:
   - Используйте макрос `sqlx::migrate!()` для указания пути к миграциям.
   - Примените миграции к пулу соединений.
   - Верните результат операции.

**HTTP API endpoints.** Реализуйте следующие endpoints в presentation/http_handlers.rs. Используйте `web::Data<Arc<AuthService>>` и `web::Data<Arc<BlogService>>` для доступа к сервисам.

Аутентификация (публичные endpoints):

1. POST /api/auth/register — регистрация нового пользователя:
   - Принимает JSON с `username, email, password`.
   - Хеширует пароль перед сохранением (используйте `Argon2`).
   - Сохраняет пользователя в БД через `UserRepository`.
   - Генерирует JWT-токен через `JwtService`.
   - Возвращает 201 Created с JSON: {`"token": "...", "user": {...}`}.
   - Обрабатывает ошибку `UserAlreadyExists` (возвращает 409 Conflict).

2. POST /api/auth/login — вход в систему:
   - Принимает JSON с `username, password`.
   - Находит пользователя по `username` через `UserRepository`.
   - Проверяет пароль (сравнение хеша).
   - Генерирует JWT-токен.
   - Возвращает 200 OK с JSON: {`"token": "...", "user": {...}`}.
   - При неверных credentials возвращает 401 Unauthorized.

CRUD-операции с постами:

1. POST /api/posts — создание поста (требует аутентификации):
2. Извлекает `user_id` из JWT-токена через middleware.
3. Принимает JSON с `title, content`.
4. Создаёт пост через BlogService с `author_id` из токена.
5. Возвращает 201 Created с телом поста.
6. GET /api/posts/{id} — получение поста (публичный):
7. Извлекает `id` из пути.
8. Получает пост через BlogService.
9. Возвращает 200 OK с телом поста или 404 Not Found.
10. PUT /api/posts/{id} — обновление поста (требует аутентификации):
    - Извлекает `user_id` из JWT-токена и `id` из пути.
    - Проверяет, что пользователь является автором поста.
    - Обновляет пост через BlogService.
    - Возвращает 200 OK с обновлённым постом или 404 Not Found / 403 Forbidden.

11. DELETE /api/posts/{id} — удаление поста (требует аутентификации):
    - Извлекает `user_id` из JWT-токена и `id` из пути.
    - Проверяет, что пользователь является автором поста.
    - Удаляет пост через BlogService.
    - Возвращает 204 No Content или 404 Not Found / 403 Forbidden.

12. GET /api/posts — список постов (публичный, с пагинацией):
    - Извлекает query-параметры limit и offset (по умолчанию `limit=10`, `offset=0`).
    - Получает список постов через BlogService.
    - Возвращает 200 OK с JSON: {`"posts": [...], "total": N, "limit": 10, "offset": 0`}.

**JWT Middleware для actix-web.** Реализуйте middleware для проверки JWT-токена в src/presentation/middleware.rs:

1. Определите структуру AuthenticatedUser с полями user_id и username.
2. Создайте функцию jwt_validator:
   - Принимает `ServiceRequest` и `BearerAuth` (извлечённый токен).
   - Получает `JwtService` из `app_data` или через замыкание (если app_data недоступен в вложенных scopes).
   - Проверяет токен через `JwtService::verify_token`.
   - Извлекает `claims` и вставляет `AuthenticatedUser` в `req.extensions_mut()`.
   - Возвращает `ServiceRequest` или ошибку 401 Unauthorized.

3. В main.rs настройте защиту маршрутов:
   - Создайте middleware через `HttpAuthentication::bearer(jwt_validator)`.
   - Примените middleware только к защищённым маршрутам (create, update, delete).
   - Публичные маршруты (list, get) оставьте без middleware.
   - Используйте `web::scope` для группировки маршрутов.

   **Минимально достаточная gRPC-часть (без стриминга): **

4. unary-методы `Register`, `Login`, `CreatePost`, `GetPost`, `UpdatePost`, `DeletePost`, `ListPosts`;
5. для `CreatePost` / `UpdatePost` / `DeletePost` — проверка JWT из metadata запроса;
6. `GetPost` и `ListPosts` — без токена (как публичные HTTP GET).
7. Корректные `tonic::Status` (в т.ч. `UNAUTHENTICATED`, `NOT_FOUND`, `INVALID_ARGUMENT` и т.д.).
8. Серверные или клиентские стримы в этом проекте не требуются.

   **gRPC-сервис.** Реализуйте все методы из proto/blog.proto в presentation/grpc_service.rs:

9. Создайте структуру BlogGrpcService, которая реализует `trait BlogService` из сгенерированного кода.
10. Используйте тот же `BlogService` и `AuthService` из application слоя, что и для HTTP handlers, чтобы избежать дублирования логики.
11. По методам:
    - `Register` и `Login` — без JWT в metadata.
    - `GetPost` и `ListPosts` — публичные, JWT не требуется.
    - `CreatePost`, `UpdatePost`, `DeletePost` — извлекайте JWT из метаданных: `request.metadata().get("authorization")`, формат `Bearer <token>`, проверка через `JwtService`, `user_id` из `claims`.
    - Вызывайте соответствующие методы `AuthService` или `BlogService`, преобразуйте модели в protobuf.

**Настройка CORS.** В main.rs настройте CORS для работы с WASM-фронтендом:

- Используйте `actix_cors::Cors`.
- Для разработки можно использовать `.allow_any_origin()`, но в продакшене используйте `whitelist` origins.
- Разрешите методы: `GET, POST, PUT, DELETE, OPTIONS`.
- Разрешите все заголовки через `.allow_any_header()`.
- Установите `max_age` для кеширования preflight-запросов.

**Запуск сервера.** В main.rs настройте запуск обоих серверов:

1. Инициализируйте логирование через `tracing-subscriber`.
2. Загрузите переменные окружения через `dotenvy::dotenv()`.
3. Подключитесь к БД:
   - Получите `DATABASE_URL` из переменных окружения.
   - Создайте `connection pool`.
   - Примените миграции.

4. Инициализируйте сервисы:
   - Создайте `JwtService` из `JWT_SECRET`.
   - Создайте репозитории (`PostgresUserRepository`, `PostgresPostRepository`).
   - Создайте `AuthService` и `BlogService`.
   - Оберните сервисы в `Arc` для разделения между HTTP и gRPC handlers.

5. Настройте HTTP-сервер (`actix-web`):
   - Создайте HttpServer с конфигурацией приложения.
   - Добавьте CORS middleware.
   - Настройте маршруты: публичные (/api/auth/\*, GET /api/posts) и защищённые (POST/PUT/DELETE /api/posts).
   - Привяжите к адресу 0.0.0.0:3000 (или другому порту).

6. Настройте gRPC-сервер (tonic):
   - Создайте `Server::builder()`.
   - Добавьте BlogServiceServer с вашей реализацией.
   - Привяжите к адресу 0.0.0.0:50051.

7. Запустите оба сервера параллельно:
   - Используйте `tokio::select!` для параллельного выполнения.
   - Обработайте ошибки завершения любого из серверов.

**Переменные окружения.** Создайте файл .env в корне blog-server:

- `DATABASE_URL` — строка подключения к PostgreSQL (например, postgres://user:password@localhost/blog_db).
- `JWT_SECRET` — секретный ключ для подписи JWT-токенов (минимум 32 символа).

  Не коммитьте .env в git! Добавьте его в .gitignore.

### Шаг 4. Реализация клиентской библиотеки (blog-client)

Это библиотека для CLI (HTTP и gRPC). WASM-фронтенд её не использует: в браузере работайте только по HTTP напрямую (см. шаг 6). На этом шаге важно объединить общие модели, транспорт и обработку ошибок в одном месте, чтобы CLI не дублировал код. Начните с базовой структуры модулей, затем постепенно наращивайте функциональность: сначала определите типы и транспорт, затем реализуйте методы аутентификации и CRUD, и только после этого добавляйте расширенные сценарии (пагинация, фильтры, работа с токеном).

**Настройка зависимостей:**

1. Добавьте в blog-client/Cargo.toml необходимые зависимости:
   - HTTP-клиент: `reqwest` с `feature json`.
   - gRPC-клиент: `tonic, tonic-build` (в build-dependencies), `prost, prost-types`.
   - Утилиты: `serde, serde_json, chrono, anyhow, thiserror, tokio`.
   - Используйте workspace зависимости, где возможно.

2. Настройте build.rs (аналогично серверу):
   - Используйте `tonic_build::configure()` для генерации клиентского кода.
   - Включите только генерацию клиента (`.build_client(true)`).

3. Укажите путь к тому же proto-файлу, что и у сервера (например `../blog-server/proto/blog.proto`).
4. Добавьте `cargo:rerun-if-changed` на этот путь.

**Структура библиотеки.** Создайте модули в src/lib.rs:

- http_client — для HTTP-запросов через `reqwest`.
- grpc_client — для gRPC-запросов через `tonic`.
- error — для обработки ошибок.

Определите:

- `Enum Transport` с вариантами `Http(String)` и `Grpc(String)` для выбора транспорта.
- Структуру `BlogClient` с полями: `transport, http_client (Option), grpc_client (Option), token (Option)`.
- Структуры `AuthResponse` и `User` для ответов аутентификации.
- Структуру `Post` для постов (или используйте protobuf-генерированные типы).

**Реализация методов BlogClient:**

- `new(transport)` — создание клиента с инициализацией HTTP или gRPC-соединения.
- `set_token(token)` и `get_token()` — управление JWT-токеном.
- `register(username, email, password)` — регистрация через HTTP или gRPC, сохранение токена.
- `login(username, password)` — вход через HTTP или gRPC, сохранение токена.
- `create_post(title, content)` — создание поста (требует токен).
- `get_post(id)` — получение поста.
- `update_post(id, title, content)` — обновление поста (требует токен).
- `delete_post(id)` — удаление поста (требует токен).
- `list_posts(limit, offset)` — список постов с пагинацией.

**Обработка ошибок:**

Создайте enum BlogClientError в src/error.rs:

- Варианты для HTTP-ошибок (`reqwest::Error`), gRPC-ошибок (`tonic::Status`), транспортных ошибок (`tonic::transport::Error`).
- Варианты для бизнес-логики: `NotFound, Unauthorized, InvalidRequest(String)`.
- Используйте `thiserror` для автоматической генерации `Error trait`.

### Шаг 5. Реализация CLI-клиента (blog-cli)

Тут понадобится библиотека blog-client для взаимодействия с сервером. CLI служит универсальным инструментом проверки бэкенда: через него удобно прогонять сценарии регистрации, логина и CRUD без поднятого фронтенда. Сначала опишите пользовательские команды и глобальные параметры, затем подключите библиотеку, настройте сохранение токена и только после этого добавляйте дополнительные флаги, обработку ошибок и человекочитаемый вывод.

**Настройка зависимостей:**

1. Добавьте в blog-cli/Cargo.toml:
   - `blog-client` как зависимость из локального пути.
   - `clap` с `feature derive` для парсинга аргументов командной строки.
   - `dotenvy` для переменных окружения (опционально).
   - `chrono` для работы с датами (опционально).
   - `tokio` из workspace.

**Структура CLI:**

1. Используйте clap для парсинга аргументов:
   - Создайте структуру `Cli` с полем `command (subcommand)` и глобальными опциями: `--grpc (флаг), --server (опциональный адрес)`.
   - Создайте `enum Commands` с вариантами: `Register, Login, Create, Get, Update, Delete, List`.
   - Для каждого варианта определите необходимые аргументы (`username, email, password, id, title, content, limit, offset).`

2. В функции main:
   - Распарсите аргументы через `Cli::parse()`.
   - Определите адрес сервера (по умолчанию localhost:8080 для HTTP или localhost:50051 для gRPC).
   - Создайте BlogClient с выбранным транспортом.
   - Попытайтесь загрузить сохранённый токен из файла .blog_token.
   - Выполните соответствующую команду через BlogClient.
   - Для Register и Login сохраните полученный токен в файл .blog_token.
   - Выведите результат операции.

**Примеры использования.** CLI должен поддерживать следующие команды:

- `blog-cli register --username "ivan" --email "ivan@example.com" --password "secret123"`.
- `blog-cli login --username "ivan" --password "secret123"`.
- `blog-cli create --title "Мой первый пост" --content "Содержание"`.
- `blog-cli create --title "Мой первый пост" --content "Содержание" --grpc (для gRPC)`.
- `blog-cli get --id 1`.
- `blog-cli update --id 1 --title "Обновлённый заголовок"`.
- `blog-cli delete --id 1`.
- `blog-cli list --limit 20 --offset 0`.

### Шаг 6. Реализация WASM-фронтенда (blog-wasm)

Это фронтенд-приложение, которое компилируется в WebAssembly и работает в браузере. На этом шаге нужно связать визуальную часть с HTTP API: определите состояние приложения (пользователь, токен, список постов), продумайте сценарии входа/выхода и убедитесь, что все запросы повторяют логику серверных эндпоинтов.

После базовой функциональности можно добавить анимации, темы и другие улучшения, но критично сначала реализовать полный пользовательский поток. Пост можно опубликовать только после авторизации, с помощью полученного JWT-токена.

Вместо `wasm-bindgen` вы можете использовать один из Rust-фреймворков для WASM-фронтенда: `Yew, Leptos, Dioxus` или `egui`. Эти фреймворки упрощают работу с состоянием, компонентами и рендерингом, но требуют изучения их API. Если вы хотите разобраться с современными подходами к Rust-фронтенду, это отличная возможность. Для базовой реализации достаточно `wasm-bindgen`, но использование фреймворка может значительно улучшить структуру кода и опыт разработки.

**Настройка проекта.** Добавьте в blog-wasm/Cargo.toml зависимости:

- `wasm-bindgen` и `wasm-bindgen-futures` для работы с JavaScript.
- `web-sys` с features: `Document, Element, HtmlElement, Window, Request, RequestInit, Response, Headers, console`.
- `gloo-net` для HTTP-запросов (версия 0.6).
- `serde, serde-wasm-bindgen, serde_json` для сериализации.
- `js-sys` для работы с JavaScript-типами.

В браузере gRPC обычно не используется из-за ограничений, поэтому WASM-фронтенд должен использовать только HTTP-транспорт. Вместо использования `blog-client`-библиотеки, делайте HTTP-запросы напрямую через `gloo-net` или `web-sys::Request`, чтобы избежать проблем с компиляцией WASM.

**Основная структура:**

1. Создайте структуру `BlogApp` с аннотацией `#[wasm_bindgen]`:
   - Поля для хранения URL-сервера и JWT-токена.
   - Методы для работы с localStorage (сохранение/загрузка токена).

2. Реализуйте методы с аннотацией `#[wasm_bindgen]`:
   - `new()` — конструктор для инициализации приложения;
   - `register(username, email, password)` — регистрация через HTTP-запрос, сохранение токена;
   - `login(username, password)` — вход через HTTP-запрос, сохранение токена;
   - `load_posts()` — загрузка списка постов (публичный endpoint);
   - `create_post(title, content)` — создание поста (требует токен в заголовке Authorization);
   - `update_post(id, title, content)` — обновление поста (требует токен);
   - `delete_post(id)` — удаление поста (требует токен);
   - `is_authenticated()` — проверка наличия токена.

3. Все методы должны возвращать `Result<JsValue, JsValue>` для работы с JavaScript:
   - Используйте `serde_wasm_bindgen::to_value()` для сериализации ответов.
   - Обрабатывайте ошибки и преобразуйте их в `JsValue`.

**Работа с localStorage.** Реализуйте функции для работы с localStorage:

- `save_token_to_storage(token)` — сохранение JWT-токена в localStorage под ключом `"blog_token"`.
- `get_token_from_storage()` — загрузка токена из localStorage.
- Используйте `web_sys::window().local_storage()` для доступа к localStorage.

**Минимальная функциональность.** WASM-фронтенд должен поддерживать:

- Форму регистрации нового пользователя (username, email, password).
- Форму входа в систему (username, password).
- Сохранение JWT-токена в localStorage браузера.
- Список всех постов (отображается при загрузке страницы, публичный endpoint).
- Форму создания нового поста (заголовок, содержание) — только для аутентифицированных пользователей.
- Редактирование существующего поста (по клику на пост) — только для автора поста.
- Удаление поста (кнопка удаления рядом с каждым постом) — только для автора поста.
- Отображение статуса аутентификации (залогинен/не залогинен).
- Базовая валидация форм (проверка на пустые поля).

**HTML для интеграции.** Создайте index.html в корне проекта:

- Подключите сгенерированный WASM-модуль через `<script type="module">`.
- Создайте формы для регистрации и входа.
- Создайте форму для создания поста.
- Создайте контейнер для отображения списка постов.
- Добавьте обработчики событий для всех форм.
- Используйте методы из BlogApp для взаимодействия с сервером.
- Обновляйте UI в зависимости от статуса аутентификации.

**Сборка и запуск:**

1. Соберите WASM-модуль через `wasm-pack build --target web`.
2. Запустите локальный HTTP-сервер (например, через python3 -m http.server 8000).
3. Откройте `http://localhost:8000` в браузере.

### Шаг 7. Документация и README

Создайте подробный README.md с:

- Описанием проекта и архитектуры: какие крейты есть, что они делают, как связаны между собой.
- Инструкциями по установке зависимостей и настройке окружения: PostgreSQL, переменные окружения, генерация JWT-ключа.
- Пошаговыми командами для сборки и запуска каждого компонента: server, client, CLI, WASM.
- Примерами реальных сценариев: curl, CLI-командами, шагами в браузере, чтобы проверяющий мог воспроизвести функциональность.
