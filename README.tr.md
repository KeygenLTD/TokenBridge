<p align="center"><img src="assets/banner.tr.svg" alt="TokenBridge" width="100%"></p>

<p align="center"><a href="README.md">English</a> · <b>Türkçe</b> · <a href="https://keygen.ltd">Keygen LTD</a></p>

# TokenBridge

**Daha akıllı düşün. Daha düşük maliyetle kodla.**

> [!IMPORTANT]
> Proje Geliştirme aşamasındadır. Henüz çalışır sürüm, doğrulanmış API entegrasyonu veya ölçülmüş token tasarrufu yoktur.

## Amaç

TokenBridge, Codex gibi ana yapay zekâ ajanlarının mimari kararları ve denetimi elinde tutarken kodlama görevlerini harici modellere devretmesini hedefleyen, Rust tabanlı yerel MCP köprüsüdür. İlk hedef NVIDIA Nemotron entegrasyonudur.

Ana modelin token tüketimini azaltmak hedeflenir; tamamen sıfırlanması garanti edilmez. Harici API'lerin kota, maliyet ve veri işleme koşulları geçerlidir.

## Planlanan mimari

![Codex, TokenBridge, Nemotron ve yerel çalışma alanı arasındaki planlanan iş akışı](assets/architecture.tr.svg)

Codex görev ve kabul kriterlerini belirler. Köprü yalnızca gerekli bağlamı yetkilendirilmiş sağlayıcıya iletir. Modelin ürettiği yamalar doğrulanır, izole çalışma alanında uygulanır ve yetkilendirilmiş testler çalıştırılır. Ana ajana kısa sonuçlar, hata bilgileri ve kullanım ölçümleri döner.

## Geliştirme ve doğrulama durumu

[![Rust kontrolleri](https://github.com/KeygenLTD/TokenBridge/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/KeygenLTD/TokenBridge/actions/workflows/rust.yml)

Aşağıdaki sonuçlar [7 numaralı CI çalışmasında](https://github.com/KeygenLTD/TokenBridge/actions/runs/47353391274) doğrulanmıştır. Yukarıdaki rozet yeni CI çalışmalarının durumunu gösterir.

| Bileşen | Durum |
| --- | --- |
| Rust derlemesi | Başarılı |
| MCP stdio protokolü ve yetkilendirme | Başarılı |
| Yama dosya yolu kontrolü | Başarılı |
| Kalıcı günlük istek kotası | Başarılı |
| Git çalışma alanına yama uygulama | Başarılı; orijinal kaynak değişmedi |
| Docker içinde çevrimdışı derleme | Entegrasyon testinde başarılı |
| Docker test dosyasını çalıştırma | 7. çalışmada izin hatası; geçici dizin seçeneği düzeltildi, yeniden test bekleniyor |
| NVIDIA ve isteğe bağlı OpenAI adaptörleri | Kodlandı; canlı API testi bekleniyor |
| Paralel görevler ve çakışma tespiti | Kodlandı; canlı doğrulama bekleniyor |
| Codex entegrasyonu ve token tasarrufu | Henüz doğrulanmadı |

## Geliştirme yol haritası

- [x] Rust derlemesi ve MCP stdio protokol/yetkilendirme testleri
- [ ] NVIDIA API adaptörü ve gerçek API testi
- [ ] Dosya kapsamı ve gizli bilgi filtreleme
- [x] Kısıtlı yama yolu doğrulama ve Git çalışma alanı entegrasyon testi
- [ ] Konteyner çalışma ortamının tam doğrulanması
- [ ] Gerçek derleme ve test çalıştırma
- [ ] Codex ile uçtan uca entegrasyon
- [ ] Token, maliyet ve gecikme karşılaştırmaları
- [x] Kalıcı günlük istek kotası testi
- [ ] Canlı çoklu sağlayıcı ve paralel görev doğrulaması
- [ ] Güvenlik denetimi ve ilk sürüm

## Güvenlik

Harici model çıktıları güvenilir kabul edilmez. Dosya sınırları, komut izinleri, gizli bilgi koruması ve yıkıcı işlemlerde yetkilendirme uygulanması hedeflenir. Özel kaynak kodu, yetkilendirilmemiş sağlayıcılara gönderilmemelidir.

## Kurulum

### Derleme ve test

```bash
git clone https://github.com/KeygenLTD/TokenBridge.git
cd TokenBridge
cargo build --release
cargo test --all-targets
```

Rust 1.89 veya üzeri (güncel kararlı sürüm önerilir) ve Git gerekir. Özel depoyu klonlamak için erişim yetkisi gerekir. Konteyner çalıştırıcısı Linux, Docker ve GNU timeout gerektirir. TOKENBRIDGE_CI_TEST_IMAGE tanımlandığında konteyner entegrasyon testi de çalışır.

Derlenen programı yerel MCP sunucusu olarak tanımlayın. TOKENBRIDGE_ROOT, sağlayıcının tam model kimliği ve güvenli ortam değişkeni üzerinden API anahtarını yapılandırın. Ayrıntılar: [kurulum ve ortam değişkenleri](docs/development.md).

### MCP araçları

| Araç | İşlev |
| --- | --- |
| delegate_code | Tek bir kapsamı belirlenmiş kodlama görevi |
| delegate_batch | Dört adede kadar bağımsız paralel görev |
| stage_patch | Onaylanmış yamayı ayrı Git çalışma alanına uygulama |
| test_worktree | Çevrimdışı Docker ortamında derleme ve test |

Ana dala otomatik birleştirme ve ücretli sağlayıcıya otomatik geçiş yoktur.

## Lisans

[GNU GPL v3.0](LICENSE) — [Keygen LTD](https://keygen.ltd) projesi.
