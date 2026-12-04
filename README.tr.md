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

## Geliştirme yol haritası

- [ ] Rust çalışma alanı ve yerel MCP sunucusu
- [ ] NVIDIA API adaptörü ve gerçek API testi
- [ ] Dosya kapsamı ve gizli bilgi filtreleme
- [ ] Yama doğrulama ve izole Git çalışma alanları
- [ ] Gerçek derleme ve test çalıştırma
- [ ] Codex ile uçtan uca entegrasyon
- [ ] Token, maliyet ve gecikme karşılaştırmaları
- [ ] Çoklu sağlayıcı, kota yönetimi ve paralel görevler
- [ ] Güvenlik denetimi ve ilk sürüm

## Güvenlik

Harici model çıktıları güvenilir kabul edilmez. Dosya sınırları, komut izinleri, gizli bilgi koruması ve yıkıcı işlemlerde yetkilendirme uygulanması hedeflenir. Özel kaynak kodu, yetkilendirilmemiş sağlayıcılara gönderilmemelidir.

## Kurulum

İlk çalışan sürüm doğrulandıktan sonra kurulum belgeleri yayımlanacaktır.

## Lisans

[GNU GPL v3.0](LICENSE) — [Keygen LTD](https://keygen.ltd) projesi.


Kurulum ve doğrulama: [geliştirme belgesi](docs/development.md). Canlı sağlayıcı, Codex ve konteyner doğrulaması henüz tamamlanmadı.
