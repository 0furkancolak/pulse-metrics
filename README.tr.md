<div align="center">

<img src="assets/logo/logo.svg" width="112" alt="Pulse Metrics logosu">

<h1>Pulse Metrics</h1>

İşlemci, bellek, disk ve ağ kullanımını pencerede, terminalde ya da Prometheus ile gösterir.

[Web sitesi](https://pulse-metrics.nafru.com/) | [İndirme](https://github.com/0furkancolak/pulse-metrics/releases/latest) | [Destek](https://github.com/sponsors/nafrucom)

[English](README.md) | Türkçe | [Deutsch](README.de.md)

[![Sürüm](https://img.shields.io/github/v/release/0furkancolak/pulse-metrics)](https://github.com/0furkancolak/pulse-metrics/releases/latest)
[![CI](https://github.com/0furkancolak/pulse-metrics/actions/workflows/ci.yml/badge.svg)](https://github.com/0furkancolak/pulse-metrics/actions/workflows/ci.yml)
[![Lisans: Apache-2.0](https://img.shields.io/badge/licence-Apache--2.0-blue)](LICENSE)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/ekran-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/ekran.png">
  <img src="docs/ekran.png" alt="Pulse Metrics penceresi: son 15 dakikanın işlemci, bellek, ağ ve disk etkinliği çizgi grafiklerde, süreçler, çekirdekler, diskler ve ağ arayüzleri tablolarda. Bütün değerler uydurmadır.">
</picture>

## Hangi sorunu çözer

Fan bağırır, siz etkinlik ekranını açana kadar geçer. Değerler normal görünür, buna yol açan süreç de çoktan listeden düşmüştür. Sunucuda ise aynı soru ayrı bir izleme kurulumu ister.

Pulse Metrics, penceresi açıkken son bir saati saklar. O ana dönüp işlemciyi, belleği ve o sırada çalışan süreçleri görebilirsiniz. Aynı program değerleri terminalde yazar ya da Prometheus'a sunar.

## Özellikler

- **Bir saatlik geçmiş.** Grafikler 1, 5 veya 15 dakikayı ya da saatin tamamını gösterir. Uzun aralıkta her nokta en yüksek değerdir, bu yüzden kısa sıçramalar kaybolmaz.
- **Tek an, bütün grafikler.** Bir grafiğin üzerine gelince bütün paneller ve süreç listesi o anı gösterir.
- **Süreçler.** Ada veya PID'ye göre aranır, işlemciye, belleğe veya çalışma süresine göre sıralanır.
- **Sizin belirlediğiniz sınırlar.** Aşılan sınır ekranda, isterseniz sistem bildirimiyle, betiklerde de 3 çıkış koduyla görünür.
- **Prometheus'a hazır.** `serve` değerleri yerel bir `/metrics` adresinde sunar.
- **Betikler için çıktı.** `once` özet veya JSON yazar, pencere görünen zamanı CSV veya JSON olarak saklar.
- **Kendi düzeniniz.** Paneller taşınabilir ve gizlenebilir. Mini pencere yalnızca işlemciyi, belleği ve ağı gösterir.
- **Süreç adları dışarı çıkmaz.** `/metrics` süreç adı içermez, süreç argümanları hiçbir yerde gösterilmez.

## Kurulum

**macOS** (13 veya üstü, Apple Silicon ve Intel) için [Homebrew](https://brew.sh) kullanılabilir. Terminal komutu da uygulamayla birlikte kurulur:

```sh
brew install --cask 0furkancolak/tap/pulse-metrics
```

**Windows** (x86_64) için [Scoop](https://scoop.sh) kullanılabilir:

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install pulse-metrics
```

**Kurulum dosyaları** [son sürümün sayfasındadır](https://github.com/0furkancolak/pulse-metrics/releases/latest): macOS için `.dmg`, Windows için `setup.exe`, Debian ve Ubuntu için `.deb` (x86_64). Diğer Linux dağıtımları için `.tar.gz` ve `SHA256SUMS` da aynı sayfadadır. Mac paketi imzalıdır ve Apple onaylıdır. Windows dosyaları imzasızdır, bu yüzden elle indirdiğiniz kopyayı açarken Windows uyarı gösterir.

**Kaynaktan** kurarken terminal için Rust 1.95 yeterlidir, pencere 1.101 ile denendi:

```sh
git clone https://github.com/0furkancolak/pulse-metrics
cd pulse-metrics
cargo install --path . --locked                  # yalnızca terminal
cargo install --path . --locked --features gui   # pencereyle birlikte
```

Ubuntu'da pencereyi derlemek için `libfontconfig-dev`, `libxkbcommon-x11-dev` ve `libwayland-dev` paketleri gerekir.

## Hızlı başlangıç

```sh
pulse-metrics gui                          # pencereyi açar
pulse-metrics once --top 5                 # özet ve en yoğun 5 süreç
pulse-metrics once --watch --interval 5    # terminalde canlı görünüm, Q kapatır
pulse-metrics once --json                  # betikler için aynı değerler
pulse-metrics serve                        # http://127.0.0.1:9185/metrics, 5 saniyede bir ölçer
```

Pencerenin en çok işe yarayan tuşları:

| Tuş | İşlevi |
| --- | --- |
| `1`, `2`, `3`, `4` | 1, 5, 15 dakikayı veya 1 saati gösterir |
| `Boşluk`, `End` | Duraklatır veya sürdürür, şimdiki ana döner |
| Sol, Sağ | Zamanda geri ve ileri gider |
| `/` | Süreçlerde arar |
| `S`, `J` | Görünen zamanı CSV veya JSON olarak saklar |
| `N` | Mini pencereye geçer ve geri döner |

Sınırlar, bildirimler ve saklanan geçmiş isteğe bağlı bir dosyada ayarlanır. Dosyanın her sistemdeki yeri [ayrıntılı başvuruda](docs/usage.tr.md#ayar-dosyası) yazar:

```ini
cpu_percent = 90
disk_percent = 90
notifications = on
keep_history = on
```

## Sınırlar

- `/metrics` adresinde kimlik doğrulama ve TLS yoktur. `--listen` ile başka bir adres seçmediğiniz sürece `127.0.0.1` dinlenir.
- GPU ölçümü yoktur, pencereden süreç sonlandırılamaz.
- Pencere yalnızca açıkken ölçer. `keep_history = on` yazılmadıysa geçmiş kapanışta silinir.
- Windows'ta testler GitHub'ın Windows Server 2022 makinesinde koşar, pencerenin ekran görüntüsüne de orada bakıldı. Orada elle kullanan olmadı. Bildirim, pil ve düşük bellek durumu gerçek bir Windows bilgisayarda denenmedi.
- Linux'ta pencerenin yalnızca önceki tasarımı denendi. Bugünkü tasarım, Wayland ve gerçek ekran kartı orada denenmedi.
- macOS'ta Apple M4 ve macOS 27.3 ile denendi. Mac paketinin Intel bölümü yalnızca Rosetta ile açılıp sürümüne bakılarak denendi, gerçek bir Intel Mac'te kullanılmadı. Bildirimler ve panelleri fareyle sürükleme denenmedi.
- Konteyner içinde değerler konteynerin sınırlarını değil, makineyi anlatır.

[Listenin tamamı](docs/usage.tr.md#sınırlar) ayrıntılı başvurudadır.

## Belgeler

- [Ayrıntılı başvuru](docs/usage.tr.md): bütün seçenekler ve tuşlar, nasıl çalıştığı, nasıl denendiği, sınırların tamamı
- [Değişiklikler](CHANGELOG.md)
- `pulse-metrics --help` seçenekleri terminalde gösterir (İngilizce)

## Katkı

Hataları ve önerilerinizi [issue](https://github.com/0furkancolak/pulse-metrics/issues) olarak yazabilirsiniz. Pull request göndermeden önce testler `cargo test --locked` ile çalıştırılabilir. Pencerenin testleri için komuta `--features gui` eklenir. Güvenlik sorunları herkese açık yazılmadan, [SECURITY.md](SECURITY.md) dosyasında anlatıldığı gibi özel olarak bildirilebilir. Diğer konular için [Nafru iletişim sayfası](https://nafru.com/tr/iletisim) kullanılabilir.

## Destek

Pulse Metrics size zaman kazandırıyorsa geliştirilmesine [GitHub Sponsors](https://github.com/sponsors/nafrucom) üzerinden destek olabilirsiniz. Destek olsanız da olmasanız da bütün özellikler ücretsiz kalır.

## Lisans

[Apache-2.0](LICENSE). Üçüncü taraf yazılımların lisansları [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt) dosyasındadır. [Nafru](https://nafru.com/tr) tarafından geliştirilir.
