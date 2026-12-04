<p align="center"><img src="assets/banner.tr.svg" alt="TokenBridge — Daha akıllı düşün, daha düşük maliyetle kodla." width="100%"></p>

<p align="center"><a href="README.md">English</a> · <b>Türkçe</b> · <a href="https://keygen.ltd">Keygen LTD</a></p>

<p align="center"><img alt="Rust" src="https://img.shields.io/badge/Rust-2024-orange?logo=rust"> <img alt="MCP stdio" src="https://img.shields.io/badge/MCP-stdio-0d9488"> <img alt="GPL v3" src="https://img.shields.io/badge/Lisans-GPLv3-blue"></p>

# TokenBridge

**Düşünmeyi ana ajana, kodlamayı harici modele bırak.** TokenBridge, Codex gibi kodlama ajanlarının mimari kararları ve denetimi elinde tutarken kapsamı belirli Rust kodlama görevlerini harici yapay zekâ modellerine devretmesini sağlayan yerel bir Rust MCP sunucusudur.

![TokenBridge mimarisi](assets/architecture.tr.svg)

## Ne işe yarar?

- Seçilen kaynak dosyalarını ve görevi açıkça yetkilendirilmiş modele iletir.
- Git yamasını, sağlayıcının bildirdiği token kullanımını ve istek süresini döndürür.
- Dört bağımsız göreve kadar paralel kodlama ve yama çakışması tespiti sunar.
- İncelenen Rust yamalarını ana çalışma alanını değiştirmeden ayrı Git çalışma alanına uygular.
- Kısıtlanmış Docker ortamında çevrimdışı Cargo testlerini çalıştırır.
- Oturumluk ve kalıcı günlük istek kotaları uygular.

TokenBridge, Codex'in yerine geçmez ve token tüketimini sıfırlamaz. Ana ajan planlama, araç çağrıları ve inceleme için token kullanmaya devam eder. Harici modelin maliyeti sağlayıcının koşullarına bağlıdır.

## Desteklenen model sağlayıcıları

| Sağlayıcı | Yapılandırma | Durum |
| --- | --- | --- |
| NVIDIA API (Nemotron ve uyumlu sohbet modelleri) | NVIDIA_API_KEY, TOKENBRIDGE_MODEL | Adaptör kodlandı; canlı istek doğrulanmadı |
| OpenAI Chat Completions | OPENAI_API_KEY, TOKENBRIDGE_OPENAI_MODEL, TOKENBRIDGE_ALLOW_PAID=1 | İsteğe bağlı; canlı istek doğrulanmadı |

Sağlayıcı kataloğundaki tam model kimliğini kullanın. Nemotron 3 Ultra'nın erişilebilirliği NVIDIA kataloğundan doğrulanmalıdır. Ücretli modele otomatik geçiş, yerel model çıkarımı veya rastgele API adresi desteği bulunmaz.

## Hangi kodlama araçlarıyla kullanılabilir?

| Kodlama ajanı / eklentisi | Bağlantı | Doğrulama |
| --- | --- | --- |
| OpenAI Codex | Yerel MCP stdio | Birincil hedef; canlı istemci testi bekleniyor |
| Claude Code | Yerel MCP stdio | Protokol açısından aday; test edilmedi |
| VS Code / GitHub Copilot | Yerel MCP stdio | Protokol açısından aday; test edilmedi |
| Diğer MCP istemcileri | Yerel stdio | İstemcinin desteğine bağlı; test edilmedi |

TokenBridge, stdio üzerinden MCP araç listeleme ve çağırma işlemlerini uygular. Bağımsız bir çalıştırılabilir programdır; henüz eklenti mağazalarında yayımlanmış bir uzantı değildir. MCP protokol testleri, gerçek istemci uyumluluk testlerinden ayrıdır.

## Kurulum

Gereksinimler: güncel kararlı Rust (en az 1.89), Cargo ve Git. CI test platformu Linux'tur. Windows ve macOS henüz doğrulanmadı; Docker test çalıştırıcısı için Linux ortamı kullanın. Özel depoyu klonlamak için yetkili erişim gerekir.

```bash
git clone https://github.com/KeygenLTD/TokenBridge.git
cd TokenBridge
cargo build --release
cargo test --all-targets
```

Çalıştırılabilir dosya `target/release/tokenbridge` (Windows'ta `.exe`) konumundadır. Sunucu web arayüzü yerine standart giriş/çıkış üzerinden haberleşir.

## Codex'e bağlama

Genellikle `~/.codex/config.toml` konumundaki Codex yapılandırmasına yerel MCP sunucusunu ekleyin. Örnek mutlak yolları ve model kimliğini kendi değerlerinizle değiştirin. Özel durum dizinini önceden oluşturun; NVIDIA_API_KEY değerini Codex'i başlatan ortamda güvenli biçimde tanımlayın.

```toml
[mcp_servers.tokenbridge]
command = "/absolute/path/TokenBridge/target/release/tokenbridge"
env_vars = ["NVIDIA_API_KEY"]

[mcp_servers.tokenbridge.env]
TOKENBRIDGE_ROOT = "/absolute/path/your-rust-project"
TOKENBRIDGE_MODEL = "YOUR_PUBLISHED_NVIDIA_MODEL_ID"
TOKENBRIDGE_ALLOW_EXTERNAL = "1"
TOKENBRIDGE_QUOTA_FILE = "/absolute/private/state/quota.log"
TOKENBRIDGE_DAILY_CALLS = "20"
TOKENBRIDGE_MAX_CALLS = "10"
```

İstemciyi yeniden başlatıp dört aracın listelendiğini kontrol edin. Diğer MCP istemcilerinde de aynı program ve ortam değişkenleri yerel stdio yapılandırmasıyla tanımlanabilir. Resmî istemci belgeleri: [Codex](https://developers.openai.com/learn/docs-mcp), [Claude Code](https://code.claude.com/docs/en/overview), [VS Code](https://code.visualstudio.com/docs/agents/reference/mcp-configuration).

## MCP araçları

| Araç | Parametreler ve işlev |
| --- | --- |
| delegate_code | task, files, authorize_external_transfer; isteğe bağlı provider (varsayılan nvidia). Yama ve kullanım bilgisi döndürür. |
| delegate_batch | tasks (1–4), authorize_external_transfer. Her görev task, files ve isteğe bağlı provider içerir. Sonuçları ve çakışma bilgisini döndürür. |
| stage_patch | patch, approved. HEAD üzerinden ayrı Git çalışma alanı oluşturur. |
| test_worktree | workspace, approved. Yapılandırılmış konteynerde çevrimdışı Cargo testi çalıştırır. |

Örnek ajan talimatı:

> İstenen Rust fonksiyonunun kodlamasını delegate_code aracılığıyla TokenBridge'e devret. Sadece gerekli kaynak dosyalarını paylaş. Yamayı incelemeden uygulama. Test ortamı yapılandırılmışsa ayrı çalışma alanında test et. İncelemeden ana dala birleştirme.

## İsteğe bağlı yama ve test yapılandırması

TOKENBRIDGE_ALLOW_PATCH=1 ve TOKENBRIDGE_WORKTREES değişkenini hedef deponun dışında bulunan mevcut, özel bir dizine ayarlayın. Yalnızca güvenilir depolarda etkinleştirin.

Test çalıştırmak için Linux üzerinde Docker ve GNU timeout kurulu olmalıdır. TOKENBRIDGE_ALLOW_TEST=1 ve TOKENBRIDGE_TEST_IMAGE değişkenini hedef projenin bağımlılıklarını önbelleğinde bulunduran, önceden yüklenmiş güvenilir Rust imajının digest değeriyle yapılandırın. Hedefte Cargo.lock bulunmalıdır. Kaynak dosyaları salt okunur bağlanır; ağ kapalıdır ve kaynak sınırları uygulanır. Ayrıntılar: [yapılandırma ve güvenlik belgesi](docs/development.md).

## Güvenlik ve sınırlar

Harici model çıktısı güvenilir kabul edilmez. Dosyaları göndermeden önce yetkilendirin; gizli bilgi filtresi sezgiseldir, kesin koruma garantisi değildir. API anahtarlarını depoya eklemeyin. Yamalar src/ altındaki normal Rust dosyalarıyla sınırlandırılır. Ana dala otomatik birleştirme yapılmaz. Docker izolasyonu kesin güvenlik garantisi değildir; ayrı ve güvenilir bir ortam kullanın. İstek kotası parasal harcama sınırı değildir.

## Test ve doğrulama

[![Rust kontrolleri](https://github.com/KeygenLTD/TokenBridge/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/KeygenLTD/TokenBridge/actions/workflows/rust.yml)

Gerçek derleme ve entegrasyon testi sonuçları [GitHub Actions](https://github.com/KeygenLTD/TokenBridge/actions) üzerinden takip edilebilir. Canlı model istekleri, istemci uyumluluğu ve karşılaştırmalı token tasarrufu henüz doğrulanmamıştır. Üretim ortamına hazır olduğu iddia edilmez.

## Lisans

[GNU GPL v3.0](LICENSE) · [Keygen LTD](https://keygen.ltd)
