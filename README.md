# Leptos UI Project

Fullstack Rust starter — **Leptos 0.8 + Axum + Tailwind CSS v4** + Clean Architecture workspace.

SSR ile ilk HTML sunucudan gelir, WASM bundle tarayıcıda devralır. Tek dil, tek binary, sıfır Node.js backend.

---

## İçindekiler

- [Gereksinimler](#gereksinimler)
- [Clone ve İlk Kurulum](#clone-ve-ilk-kurulum)
- [Projeyi Nasıl Başlatırsın](#projeyi-nasıl-başlatırsın)
- [Ortam Değişkenleri](#ortam-değişkenleri)
- [Birden Fazla HTTP API Nasıl Kullanılır](#birden-fazla-http-api-nasıl-kullanılır)
- [Yeni Sayfa / Route Eklemek](#yeni-sayfa--route-eklemek)
- [Yeni Server Function Eklemek](#yeni-server-function-eklemek)
- [Docker ile Çalıştırma](#docker-ile-çalıştırma)
- [Proje Yapısı](#proje-yapısı)
- [Mimari](#mimari)
- [Derleme Kontrolleri](#derleme-kontrolleri)

---

## Gereksinimler

| Araç | Versiyon | Kurulum |
|---|---|---|
| Rust (stable) | ≥ 1.80 | `rustup update stable` |
| wasm32 target | — | `rustup target add wasm32-unknown-unknown` |
| cargo-leptos | ≥ 0.3 | `cargo binstall cargo-leptos` |
| Node.js | ≥ 18 | [nodejs.org](https://nodejs.org) |
| Docker | herhangi | [docker.com](https://docker.com) _(opsiyonel)_ |

---

## Clone ve İlk Kurulum

```bash
git clone <repo-url>
cd leptos-ui-project

# 1. Tailwind CSS bağımlılıkları
npm install

# 2. .env dosyasını oluştur
cp .env.example .env
# .env'i düzenle — en azından AUTH_API_BASE_URL'i kendi API adresine ayarla

# 3. Dev sunucusunu başlat
cargo leptos watch
```

Uygulama **http://127.0.0.1:3000** adresinde açılır.  
Kod değiştirince Leptos otomatik yeniden derler ve tarayıcıyı refresh eder.

---

## Projeyi Nasıl Başlatırsın

### 1. Geliştirme — hot-reload ile

```bash
cargo leptos watch
```

Tailwind'i ayrı bir terminalde izlemek istersen:

```bash
# Terminal 1
npm run watch:css

# Terminal 2
cargo leptos watch
```

### 2. Production Build + Çalıştırma

```bash
# CSS minify + SSR binary + WASM bundle derle
npm run build:css
cargo leptos build --release

# Binary'yi çalıştır (doğrudan)
LEPTOS_SITE_ADDR="0.0.0.0:3000" ./target/release/leptos-ui-project
```

Release binary tek dosyadır; `target/site/` klasörünü yanında bulundurması gerekir (veya `LEPTOS_SITE_ROOT` env var ile özel yol belirt).

### 3. Docker ile çalıştırma

Bak → [Docker ile Çalıştırma](#docker-ile-çalıştırma)

### 4. Sadece derleme kontrolü (binary üretmeden)

```bash
# SSR (sunucu tarafı)
cargo check --features ssr

# WASM (tarayıcı tarafı)
cargo check --features hydrate --target wasm32-unknown-unknown

# Tüm workspace crate'leri
cargo check --workspace
```

### 5. Testler

```bash
# Tüm workspace
cargo test --workspace

# Sadece domain (hızlı, framework bağımlılığı yok)
cargo test -p domain

# Sadece infrastructure (HTTP client logic)
cargo test -p infrastructure
```

---

## Ortam Değişkenleri

Geliştirmede `.env` dosyası otomatik yüklenir (`dotenvy`).  
Production'da gerçek environment variable'lar kullanılır, `.env` dosyasına gerek yok.

`.env.example` dosyasını kopyala ve düzenle:

```bash
cp .env.example .env
```

| Değişken | Varsayılan | Açıklama |
|---|---|---|
| `APP_ENV` | `development` | `production` yapınca JSON log + sıkı CORS |
| `APP_ALLOWED_ORIGINS` | _(boş)_ | Prod'da izin verilen originler, virgülle ayrılmış |
| `APP_CORS_ALLOW_CREDENTIALS` | `false` | Cookie/auth için `true` yap |
| `APP_MAX_BODY_BYTES` | `2097152` | Max request body (2 MB) |
| `APP_REQUEST_TIMEOUT_SECS` | `30` | Request timeout |
| `APP_API_RATE_PER_SECOND` | `1` | `/api/*` rate limit (req/sn) |
| `APP_API_RATE_BURST` | `120` | `/api/*` burst kapasitesi |
| `APP_AUTH_RATE_PER_SECOND` | `4` | `/auth/*` rate limit (req/sn) |
| `APP_AUTH_RATE_BURST` | `5` | `/auth/*` burst kapasitesi |
| `AUTH_API_BASE_URL` | `http://localhost:8081` | Auth servisi base URL |
| `AUTH_API_TIMEOUT_SECS` | `10` | Auth servisi timeout |
| `AUTH_API_MAX_RETRIES` | `3` | Auth servisi retry sayısı (exponential backoff) |
| `AUTH_API_BEARER_TOKEN` | _(boş)_ | Auth servisi için static Bearer token |

---

## Birden Fazla HTTP API Nasıl Kullanılır

Proje **named HTTP client** pattern'ı kullanır. Her harici API kendi client'ına sahiptir, bağımsız `base_url`, `timeout`, `retry` ve `bearer_token` ile yapılandırılır.

### Mevcut Durum

`crates/infrastructure/src/http/client_registry.rs`:

```rust
pub struct ApiClientRegistry {
    pub auth: AuthApiClient,
    // buraya yeni client'lar eklenir
}
```

### Yeni Bir API Eklemek (örnek: Payment API)

**Adım 1** — Client dosyasını oluştur:

```
crates/infrastructure/src/http/payment_client.rs
```

```rust
use super::{base::BaseHttpClient, config::HttpClientConfig};
use application::{errors::AppError, ports::HttpPort};

#[derive(Clone)]
pub struct PaymentApiClient {
    http: BaseHttpClient,
}

impl PaymentApiClient {
    pub fn new(config: &HttpClientConfig) -> Self {
        Self { http: BaseHttpClient::new(config) }
    }

    pub async fn charge(&self, amount: u64) -> Result<ChargeResponse, AppError> {
        self.http.post("/v1/charge", &ChargeRequest { amount }).await
    }
}
```

**Adım 2** — `http/mod.rs`'e ekle:

```rust
pub mod payment_client;
```

**Adım 3** — `ApiClientRegistry`'ye ekle:

```rust
pub struct ApiClientRegistry {
    pub auth:    AuthApiClient,
    pub payment: PaymentApiClient,  // YENİ
}

impl ApiClientRegistry {
    pub fn from_env() -> Self {
        Self {
            auth:    AuthApiClient::new(&HttpClientConfig::from_env("AUTH_API")),
            payment: PaymentApiClient::new(&HttpClientConfig::from_env("PAYMENT_API")),  // YENİ
        }
    }
}
```

**Adım 4** — `.env.example`'a env var'ları ekle:

```env
PAYMENT_API_BASE_URL=https://api.payment.com
PAYMENT_API_TIMEOUT_SECS=15
PAYMENT_API_MAX_RETRIES=2
PAYMENT_API_BEARER_TOKEN=sk_live_xxxx
```

**Adım 5** — Leptos server function'da kullan:

```rust
// src/server/api.rs
#[server(ProcessPayment, "/api")]
pub async fn process_payment(amount: u64) -> Result<String, ServerFnError> {
    use leptos_axum::extract;
    use axum::Extension;
    
    let state = expect_context::<AppState>();
    let result = state.api_clients.payment.charge(amount).await
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    
    Ok(result.transaction_id)
}
```

Her client **bağımsız connection pool** kullanır, birbirini bloke etmez.  
Retry mekanizması **exponential backoff** ile çalışır: 1. deneme hemen, 2. deneme ~1s sonra, 3. deneme ~2s sonra.

---

## Yeni Sayfa / Route Eklemek

**Adım 1** — Sayfa dosyasını oluştur:

```rust
// src/pages/dashboard.rs
use leptos::prelude::*;

#[component]
pub fn DashboardPage() -> impl IntoView {
    view! {
        <h1>"Dashboard"</h1>
    }
}
```

**Adım 2** — `src/pages/mod.rs`'e ekle:

```rust
pub mod dashboard;
```

**Adım 3** — `src/app.rs`'e route ekle:

```rust
use crate::pages::dashboard::DashboardPage;

// Routes bloğu içinde:
<Route path=StaticSegment("/dashboard") view=DashboardPage/>
```

Route otomatik olarak hem SSR hem de client-side navigation için çalışır.

---

## Yeni Server Function Eklemek

Server function'lar tarayıcıda çağrılır, sunucuda çalışır. Tam tip güvenliği var.

```rust
// src/server/api.rs
use leptos::prelude::*;

#[server(GetUserProfile, "/api")]
pub async fn get_user_profile(user_id: String) -> Result<UserProfile, ServerFnError> {
    // Bu kod sadece sunucuda çalışır
    let state = expect_context::<AppState>();
    
    let user = state.api_clients.auth
        .get_user(&user_id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    
    Ok(UserProfile {
        id: user.id.to_string(),
        email: user.email.to_string(),
        name: user.display_name,
    })
}
```

Tarayıcı tarafında çağır:

```rust
// Herhangi bir Leptos component içinde
let profile = Resource::new(|| (), |_| get_user_profile("user-123".to_string()));
```

---

## Yeni `/auth` veya `/api` Route Eklemek (REST endpoint)

Leptos server function'ların yanı sıra saf Axum handler'ları da ekleyebilirsin:

```rust
// src/server/routes/auth.rs içine ekle
use axum::{Json, extract::State};

async fn login_handler(
    State(state): State<AppState>,
    Json(body): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, ApiError> {
    let user = state.api_clients.auth
        .login(&body.email, &body.password)
        .await?;
    
    Ok(Json(LoginResponse { token: "..." }))
}

// auth_router() içinde:
pub fn auth_router(...) -> Router<AppState> {
    Router::<AppState>::new()
        .route("/login", post(login_handler))  // /auth/login
        .layer(GovernorLayer::new(auth_governor))
}
```

---

## Docker ile Çalıştırma

### Geliştirme ortamı olmadan production image build

```bash
# Image'ı build et (ilk sefer uzun sürer — Rust derleme)
docker build -t leptos-ui-project .

# Container'ı çalıştır
docker run \
  -p 3000:3000 \
  --env APP_ENV=production \
  --env APP_ALLOWED_ORIGINS=https://senindomain.com \
  --env AUTH_API_BASE_URL=https://auth.senindomain.com \
  --env AUTH_API_BEARER_TOKEN=sk_live_xxxx \
  leptos-ui-project
```

### .env dosyası ile çalıştır

```bash
docker run -p 3000:3000 --env-file .env leptos-ui-project
```

### Docker Compose (tavsiye edilen)

```yaml
# docker-compose.yml
services:
  app:
    build: .
    ports:
      - "3000:3000"
    env_file:
      - .env
    restart: unless-stopped
```

```bash
docker compose up -d
docker compose logs -f app
```

### Multi-stage build nasıl çalışır?

`Dockerfile` iki aşamalıdır:

| Aşama | İçerik |
|---|---|
| **builder** | Rust + Node.js kurulur, `cargo leptos build --release` çalışır |
| **runtime** | Sadece binary + `target/site/` kopyalanır, ~50 MB final image |

Production image'ında Rust araçları yoktur, sadece çalıştırmak için gereken minimum dosyalar bulunur.

---

## Proje Yapısı

```
leptos-ui-project/
├── Cargo.toml              # Workspace root + ana crate tanımı
├── Dockerfile              # Multi-stage production build
├── package.json            # Tailwind CSS toolchain
├── .env.example            # Tüm env var'ların şablonu
│
├── crates/                 # Clean Architecture iç crate'leri
│   ├── domain/             # Katman 1: Saf Rust — framework bağımlılığı YOK
│   │   └── src/
│   │       ├── entities/   # User vb. struct'lar
│   │       ├── value_objects/  # UserId, Email (newtype'lar)
│   │       └── errors.rs   # DomainError
│   │
│   ├── application/        # Katman 2: Use case'ler + port trait'leri
│   │   └── src/
│   │       ├── ports/      # AuthPort, HttpPort (trait'ler = interface'ler)
│   │       ├── use_cases/  # İş mantığı — trait'e bağımlı, somut tipe değil
│   │       └── errors.rs   # AppError
│   │
│   └── infrastructure/     # Katman 3: Dış dünya adaptörleri
│       └── src/
│           ├── http/
│           │   ├── base.rs             # BaseHttpClient (reqwest + retry)
│           │   ├── config.rs           # HttpClientConfig (env'den yüklenir)
│           │   ├── client_registry.rs  # ApiClientRegistry (tüm named client'lar)
│           │   └── auth_client.rs      # AuthApiClient — AuthPort'u implement eder
│           └── db/         # İleride: SQLx repository'leri buraya gelir
│
├── style/
│   └── main.css            # Tailwind CSS giriş noktası
│
├── public/                 # Static dosyalar (favicon vb.)
│
└── src/                    # Katman 4: Sunum — Leptos + Axum
    ├── main.rs             # Sunucu başlatma (bootstrap only)
    ├── lib.rs              # WASM hydration giriş noktası
    ├── app.rs              # Leptos Router + root component
    ├── error_template.rs   # Hata boundary şablonu
    │
    ├── components/
    │   ├── ui/             # 100+ UI bileşeni (Button, Card, Badge vb.)
    │   ├── layout/         # AppShell, Header, Sidebar, Breadcrumb
    │   └── hooks/          # useThemeMode, useForm, usePagination vb.
    │
    ├── pages/              # Sayfa bileşenleri
    │   ├── home.rs
    │   ├── login.rs
    │   └── not_found.rs
    │
    └── server/             # Sunucu tarafı kod
        ├── api.rs          # #[server] fonksiyonları
        ├── config.rs       # AppConfig (env → struct)
        ├── errors.rs       # ApiError: IntoResponse + From<AppError>
        ├── state.rs        # AppState { leptos_options, api_clients }
        ├── middleware/
        │   └── layers.rs   # security_headers, wasm_content_type, cache_control
        └── routes/
            ├── api.rs      # /api/* REST endpoint'leri
            ├── auth.rs     # /auth/* (ayrı, sıkı rate limit)
            └── static_assets.rs  # /pkg/* (1 yıl cache)
```

---

## Mimari

### Katmanlı Bağımlılık (Dependency Rule)

```
┌─────────────────────────────────────────────┐
│            src/ (Leptos + Axum)             │  Katman 4: Sunum
│  components / pages / server / main.rs      │
└──────────────┬──────────────────────────────┘
               │ depends on
┌──────────────▼──────────────────────────────┐
│           crates/infrastructure             │  Katman 3: Adaptörler
│   reqwest clients, DB adapters (ileride)    │
└──────────────┬──────────────────────────────┘
               │ depends on
┌──────────────▼──────────────────────────────┐
│           crates/application                │  Katman 2: Use Case'ler
│   AuthPort, HttpPort trait'leri             │
└──────────────┬──────────────────────────────┘
               │ depends on
┌──────────────▼──────────────────────────────┐
│             crates/domain                   │  Katman 1: İş Kuralları
│   User, Email, UserId, DomainError          │
│   (framework bağımlılığı YOK)               │
└─────────────────────────────────────────────┘
```

**Kural:** Ok yönünün tersi mümkün değil. `domain` hiçbir şeye bağımlı olmaz.

### SSR + Hydration Akışı

```
Tarayıcı                           Sunucu (Axum)
    │                                    │
    │  GET /dashboard                    │
    │ ─────────────────────────────────► │
    │                           Leptos SSR render
    │                           HTML üretilir
    │ ◄───────────────────────────────── │
    │  Tam HTML (SEO-ready)              │
    │                                    │
    │  [WASM bundle indirilir]           │
    │  hydrate() çağrılır                │
    │  Leptos DOM'u devralır             │
    │                                    │
    │  Kullanıcı butona basar            │
    │  #[server] fn çağrısı              │
    │ ─────────────────────────────────► │  /api/get_user_profile
    │ ◄───────────────────────────────── │  Result<UserProfile, ServerFnError>
```

### Middleware Stack (İstek Sırası)

```
İstek gelir
    │
    ▼ TimeoutLayer (30s)
    ▼ GovernorLayer — genel API rate limit (IP bazlı)
    ▼ CorsLayer
    ▼ TraceLayer — request/response log
    ▼ SetRequestIdLayer — X-Request-ID üret
    ▼ PropagateRequestIdLayer — response'a taşı
    ▼ CompressionLayer — gzip/brotli/zstd
    ▼ CatchPanicLayer — handler panikleyince server ayakta kalır
    ▼ DefaultBodyLimit — max body size
    ▼ security_headers_middleware — CSP, HSTS, X-Frame-Options vb.
    ▼ cache_control_middleware — /pkg/* hariç no-cache
    ▼ wasm_content_type_middleware — .wasm → application/wasm
    ▼
    ├── /pkg/*    — ServeDir (1 yıl cache, immutable)
    ├── /auth/*   — Auth router (ayrı, sıkı rate limit: 4 req/s)
    ├── /api/*    — API router + Leptos server functions
    └── /*        — Leptos SSR + fallback
```

### Feature Flag'ler

| Flag | Nerede derlenir | Ne aktifleşir |
|---|---|---|
| `hydrate` | `wasm32-unknown-unknown` | `wasm-bindgen`, `console_error_panic_hook`, DOM API'leri |
| `ssr` | native (server binary) | `axum`, `tokio`, `leptos_axum`, tüm infrastructure crate'leri |

İkisi **birbirini dışlar** — `cargo-leptos` build sırasında otomatik ayırır.

---

## Nerede Ne Kullanılır — Hızlı Rehber

| İhtiyaç | Nereye gider |
|---|---|
| Yeni UI bileşeni | `src/components/ui/` |
| Yeni sayfa | `src/pages/` + `src/app.rs`'de route |
| Sunucudan veri çekme | `src/server/api.rs`'de `#[server]` |
| Yeni REST endpoint | `src/server/routes/api.rs` veya `auth.rs` |
| Yeni harici API client | `crates/infrastructure/src/http/` |
| İş kuralı / entity | `crates/domain/src/entities/` |
| Use case / servis mantığı | `crates/application/src/use_cases/` |
| Ortam değişkeni | `src/server/config.rs`'e alan ekle + `.env.example`'a belge |
| Layout değişikliği | `src/components/layout/app_shell.rs` |
| Global CSS | `style/main.css` |
| Static dosya | `public/` klasörüne koy |

---

## Derleme Kontrolleri

```bash
# Hepsini tek seferde kontrol et
cargo check --workspace && \
cargo check --features ssr && \
cargo check --features hydrate --target wasm32-unknown-unknown

# Clippy (uyarıları hata say)
cargo clippy --workspace -- -D warnings
cargo clippy --features ssr -- -D warnings
```

---

## Lisans

MIT
