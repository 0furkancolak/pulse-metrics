<p align="center"><img src="assets/logo/logo.svg" width="160" alt="Pulse Metrics logosu: yarısından çoğu yanan bir kadranın içinde nabız çizgisi"></p>

# pulse-metrics

[English](README.en.md)

CPU, bellek, disk ve ağ ölçümlerini toplayan küçük bir Rust programı. Üç şekilde kullanılabilir:

- `once`: o anki durumu okunur bir özet veya JSON olarak yazar ve çıkar.
- `serve`: ölçümleri düzenli aralıklarla toplar ve yerel `/metrics` adresinde Prometheus metin biçiminde sunar.
- `gui`: son bir saati gösteren bir pencere açar. İsteğe bağlıdır, `gui` özelliğiyle derlenmesi gerekir.

![Açık temada pencere: CPU, bellek, ağ ve disk için eksenli çizgi grafikler, çekirdekler, diskler, ağ arayüzleri ve süreçler için tablolar](docs/ekran.png)

<details>
<summary>Koyu tema</summary>

![Koyu temada aynı pencere](docs/ekran-koyu.png)

</details>

Görüntüler macOS 27.3 üzerindeki gerçek pencereden alındı. İçindeki bütün ölçümler, diskler ve süreç adları uydurmadır: bu iş için ölçümlerin yerine yapay değer veren, depoda bulunmayan geçici bir derleme kullanıldı.

## Kurulum

**macOS**, [Homebrew](https://brew.sh) ile. Paket Apple Silicon ve Intel işlemcide çalışır:

```sh
brew install --cask 0furkancolak/tap/pulse-metrics
```

**Linux** için paket Releases sayfasındadır.

**Windows**, [Scoop](https://scoop.sh) ile:

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install pulse-metrics
```

Kurulum dosyaları [son sürümün sayfasında](https://github.com/0furkancolak/pulse-metrics/releases/latest): Mac için `.dmg`, Windows için `-setup.exe`, Debian ve Ubuntu için `.deb`. Windows dosyası imzasız olduğu için ilk açılışta uyarı çıkar.

Paketler [Releases](https://github.com/0furkancolak/pulse-metrics/releases) sayfasından elle de indirilebilir. Pencere bütün paketlerde vardır.

- **macOS (Apple Silicon ve Intel, 13 veya üstü):** `.zip` içindeki `Pulse Metrics.app`, `Applications` klasörüne taşınıp çift tıklanarak açılabilir. Komut satırı için aynı paketteki `pulse-metrics` dosyası `PATH` üzerindeki bir klasöre kopyalanabilir. Paket imzalı ve Apple onaylıdır.
- **Linux (x86_64, glibc 2.35 veya üstü):** Paketteki program `libxcb`, `libxcb-xkb` ve `libxkbcommon-x11` kitaplıklarını ister (Ubuntu'da `libxcb-xkb1` ve `libxkbcommon-x11-0`), pencere ayrıca bir Vulkan sürücüsü ister. Uygulama menüsüne şöyle eklenebilir:

  ```console
  $ install -Dm755 pulse-metrics ~/.local/bin/pulse-metrics
  $ install -Dm644 pulse-metrics.desktop ~/.local/share/applications/pulse-metrics.desktop
  $ install -Dm644 pulse-metrics.svg ~/.local/share/icons/hicolor/scalable/apps/pulse-metrics.svg
  ```

  Simgenin menüde görünmesi için `~/.local/bin` klasörünün `PATH` üzerinde olması gerekir.
- **Windows (x86_64):** `.zip` içindeki `pulse-metrics.exe`, `PATH` üzerindeki bir klasöre kopyalanabilir. Pencere `pulse-metrics --gui` ile açılır. Paket imzasızdır, elle indirilirse Windows ilk açılışta uyarır.
- **Kaynaktan:** Aşağıdaki iki bölümde anlatılır. Paketin kendisi `packaging/package.sh` ile `dist/` altında üretilir.

## Çalıştırma

Penceresiz sürüm için Rust 1.95 veya üstü yeterlidir.

```console
$ cargo build --release --locked
$ ./target/release/pulse-metrics once
CPU      0.5% busy on 4 logical CPUs
Load     0.41 0.57 0.25 (1, 5, 15 minutes)
Uptime   3 min
Memory   15.3 GiB available of 15.7 GiB
Swap     none
Disks
  /  59.4 GiB available of 252.0 GiB (ext4)
Disk activity (totals since the machine started)
  /dev/vda  read 279.4 MiB, written 3.0 GiB
Network (totals since the interface came up)
  eth0  received 50.6 MiB, transmitted 1.1 MiB, errors 0
  lo  received 47.5 MiB, transmitted 47.5 MiB, errors 0
Agent    0.00 s CPU time, 2.6 MiB resident memory
```

(Çıktı kısaltılmıştır.)

`--top <N>` en çok CPU ve bellek kullanan 1 ile 100 arası süreci ad ve PID ile ekler. `--json` aynı ölçümleri tek satırlık JSON olarak yazar. Oranlar 0 ile 1 arasındadır, yalnızca süreçlerde bir çekirdeğin tamamı 1 sayılır. Sistemin bildirmediği değerler `null` olur.

```console
$ ./target/release/pulse-metrics once --json --top 5
```

`--watch` terminalde canlı bir görünüm açar: CPU grafiği, bellek ve disk doluluğu, hızlar ve süreçler. `C` ve `M` süreçleri sıralar, `Q`, `Esc` veya Ctrl-C kapatır. Ölçüm aralığı `--interval <SANİYE>` ile değiştirilebilir (varsayılan 2). Çıktı bir terminale gitmiyorsa ölçümler art arda yazılır, `--json` ile her satır bir ölçümdür.

```console
$ ./target/release/pulse-metrics once --watch
$ ./target/release/pulse-metrics once --watch --json --interval 10 >> olcumler.jsonl
```

```console
$ ./target/release/pulse-metrics serve
listening on http://127.0.0.1:9185/metrics, collecting every 5s

$ curl -s http://127.0.0.1:9185/metrics | grep receive_bytes
# HELP host_network_receive_bytes_total Bytes received.
# TYPE host_network_receive_bytes_total counter
host_network_receive_bytes_total{interface="eth0"} 53092912
host_network_receive_bytes_total{interface="lo"} 49807499
```

`serve` seçenekleri:

| Seçenek | Anlamı | Varsayılan |
| --- | --- | --- |
| `--listen <IP:PORT>` | Dinlenecek adres. Port 0 verilirse boş bir port seçilir ve yazdırılır. | `127.0.0.1:9185` |
| `--interval <SANİYE>` | İki toplama arasındaki süre, 1 ile 3600 arası. | `5` |

Program Ctrl-C veya `SIGTERM` (Windows'ta Ctrl-C veya Ctrl-Break) ile durdurulabilir. Çıkış kodu çalışma hatasında 1, hatalı argümanda 2, `once` bir sınırın aşıldığını bulduğunda 3 olur.

Prometheus tarafındaki ayar şöyle yazılabilir:

```yaml
scrape_configs:
  - job_name: pulse-metrics
    static_configs:
      - targets: ["127.0.0.1:9185"]
```

## Ayar dosyası

Dosya isteğe bağlıdır ve elle yazılır. Yeri Linux'ta `~/.config/pulse-metrics/settings.conf`, macOS'ta `~/Library/Application Support/pulse-metrics/settings.conf`, Windows'ta `%APPDATA%\pulse-metrics\settings.conf` olur. `XDG_CONFIG_HOME` ayarlıysa o klasör kullanılır. Dosya yoksa hiçbir sınır denetlenmez.

```ini
# Aşıldığında uyarı veren sınırlar
cpu_percent = 90
memory_percent = 90
swap_percent = 50
disk_percent = 90
temperature_celsius = 85
# Pil kullanılırken bu değere inince uyarır
battery_percent = 15

# Sistem bildirimi: on veya off (varsayılan off)
notifications = on
# Pencerenin geçmişi diskte saklansın mı (varsayılan off)
keep_history = on
```

- Aşılan sınır pencerede ve `once --watch` görünümünde yazıyla gösterilir. `once` uyarıyı stderr'e yazar ve 3 koduyla çıkar.
- CPU sınırı pencerede ve terminalde canlı görünümde son bir dakikanın ortalamasına bakar. Tek seferlik `once` yalnızca yarım saniyelik ölçümünü bilir.
- Bildirimler Linux'ta `notify-send`, macOS'ta `osascript`, Windows'ta PowerShell ile gösterilir (orada gönderen olarak "Windows PowerShell" yazar). Sınır çevresinde gidip gelen bir değer 5 dakika içinde yeniden bildirilmez. `serve` bildirim göstermez, bunun için Prometheus uyarıları kullanılabilir.
- Hatalı bir satır, satır numarasıyla birlikte hata olarak yazılır.

## Pencere

Pencere için güncel kararlı Rust gerekir (1.101 ile denendi). `gui` özelliği yüzlerce ek paket derlediği için varsayılan olarak kapalıdır. Özellik olmadan derlenmiş programda `gui` komutu nasıl kurulacağını söyleyip çıkar.

```console
$ cargo install --path . --locked --features gui
$ pulse-metrics gui
```

`pulse-metrics --gui` de aynı pencereyi açar.

Ubuntu'da derlemek için `libfontconfig-dev`, `libxkbcommon-x11-dev` ve `libwayland-dev`, çalıştırmak için bir Vulkan sürücüsü (örneğin `libvulkan1` ve `mesa-vulkan-drivers`) gerekir.

Pencere yalnızca çalıştığı bilgisayarı gösterir ve saniyede bir ölçer. Şu anki değerler birimleriyle yazılır, zaman içindeki değişim eksenli çizgi grafiklerde, diskler, ağ arayüzleri ve süreçler tablolarda durur. Pencere daraldıkça paneller altı sütundan dörde ve ikiye yeniden dizilir.

- **Ortak zaman çizgisi:** Fareyle bir grafiğin üzerine gelindiğinde bütün paneller o ana ait değerleri ve süreçleri gösterir.
- **Geriye bakma:** Görünüm duraklatılabilir, son bir saat içinde gezilebilir. Alttaki şerit bütün saati gösterir, tıklanan yere gidilir.
- **Ayrıntı:** Bir panele tıklandığında bütün pencereyi kaplar: büyük grafik, en düşük, ortalama ve en yüksek değer, o andaki süreçler, ağ ve disk için aygıt seçimi. Disk ve ağ arayüzü panelleri bütün satırların tablosunu açar.
- **Süreçler:** Tam listede ad, PID, CPU, bellek ve çalışma süresi vardır. Ad veya PID ile aranabilir, her sütuna göre sıralanabilir. Dar pencerede PID ve süre gizlenir.
- **Düzenleme:** Paneller sürüklenerek veya oklarla taşınabilir, gizlenebilir. Düzen, tema ve aralık bir sonraki açılışta korunur.
- **Mini pencere:** 260x120 boyutunda CPU, bellek ve ağ. Pencereyi elle küçültmek de aynı görünümü verir.
- **Dışa aktarma:** Görünen zaman aralığı CSV veya JSON olarak `Downloads` klasörüne, yoksa ev klasörüne yazılır. Var olan dosyanın üzerine yazılmaz.
- **Dolma tahmini:** En az 10 dakikalık ölçümde bir disk düzenli doluyorsa, bu hızla ne kadar süre kaldığı "Estimate" sözcüğüyle yazılır. Bu yalnızca son bir saatin eğilimidir.
- **Menü:** Seyrek kullanılan işler (kaydetme, düzenleme, mini pencere, görünüm) araç çubuğundaki üç noktalı menüde ve macOS'ta ekranın üstündeki menü çubuğunda bulunur.
- Sıcaklık ve pil panelleri yalnızca makine bu değerleri bildiriyorsa görünür.

| Tuş | İşlev |
| --- | --- |
| `1`, `2`, `3`, `4`, `Cmd` / `Ctrl` ile de | 1, 5, 15 dakika veya 1 saat |
| Boşluk, `Cmd+P` / `Ctrl+P` | Duraklatır veya sürdürür |
| `End` | Canlı ana döner |
| Sol, sağ | Zamanda geri ve ileri gider |
| `Shift` + sol, sağ | Zaman çizgisini kaydırır |
| `/`, `Cmd+F` / `Ctrl+F` | Süreç arar |
| `C`, `M` | Süreçleri CPU veya belleğe göre sıralar |
| `L`, `Cmd+L` / `Ctrl+L` | Panelleri düzenler |
| `N`, `Cmd+Shift+M` / `Ctrl+Shift+M` | Mini pencereye geçer veya geri döner |
| `S`, `Cmd+S` / `Ctrl+S` | CSV olarak kaydeder |
| `J`, `Cmd+Shift+S` / `Ctrl+Shift+S` | JSON olarak kaydeder |
| `T`, `Cmd+T` / `Ctrl+T` | Görünüm: sistem, açık, koyu. İlk açılışta sistemin görünümü kullanılır |
| `Tab`, `Shift+Tab`, `Enter` | Paneller ve düğmeler arasında gezer, seçer |
| `Esc` | Menüyü kapatır, aramayı temizler, bütün panellere döner |
| `R` | Ölçüm başlatılamadıysa yeniden dener |
| Yukarı, aşağı, `Page Up`, `Page Down` | Kaydırır |
| `Cmd+Q` / `Ctrl+Q`, `Cmd+W` / `Ctrl+W` | Programı kapatır |

`keep_history = on` ile son bir saat `~/.local/state/pulse-metrics/history.tsv` dosyasında (macOS'ta `Application Support` klasöründe, Windows'ta `%LOCALAPPDATA%\pulse-metrics` altında) saklanır ve sonraki açılışta gösterilir. Dosya 4 MiB'ı geçmez, yalnızca kullanıcının kendisi okuyabilir ve süreç adı içermez. Windows'ta dosya bulunduğu klasörün izinlerini alır: kullanıcı profili başkalarına kapalıdır, ama `XDG_STATE_HOME` ile profil dışında bir klasör seçilirse o klasörün izinleri geçerli olur.

## Ölçümler

| Ad | Tür | Etiketler |
| --- | --- | --- |
| `host_load1`, `host_load5`, `host_load15` (Windows'ta yok) | gauge | |
| `host_uptime_seconds` | gauge | |
| `host_cpu_usage_ratio` (0 ile 1 arası) | gauge | `cpu` |
| `host_memory_total_bytes`, `host_memory_available_bytes` | gauge | |
| `host_swap_total_bytes`, `host_swap_free_bytes` | gauge | |
| `host_temperature_celsius` (sensör varsa) | gauge | `sensor` |
| `host_battery_charge_ratio` (pil varsa, 0 ile 1 arası) | gauge | |
| `host_filesystem_size_bytes`, `host_filesystem_available_bytes` | gauge | `device`, `fstype`, `mountpoint` |
| `host_disk_read_bytes_total`, `host_disk_written_bytes_total` | counter | `device` |
| `host_network_receive_bytes_total`, `host_network_transmit_bytes_total` | counter | `interface` |
| `host_network_receive_packets_total`, `host_network_transmit_packets_total` | counter | `interface` |
| `host_network_receive_errors_total`, `host_network_transmit_errors_total` | counter | `interface` |
| `process_cpu_seconds_total` (programın kendisi) | counter | |
| `process_resident_memory_bytes` (programın kendisi) | gauge | |
| `pulse_metrics_collections_total` | counter | |
| `pulse_metrics_collection_duration_seconds` | gauge | |
| `pulse_metrics_last_collection_timestamp_seconds` | gauge | |

## Nasıl çalışır

- Ana iş parçacığı ölçümleri [`sysinfo`](https://crates.io/crates/sysinfo) ile toplar, metne çevirir ve son sayfa olarak saklar.
- Dört ayrı iş parçacığı istekleri yanıtlar. Bunlar yalnızca hazır sayfayı kopyalar, bu yüzden yavaş bir istemci toplamayı geciktirmez. `tests/serve.rs` bunu dört sessiz bağlantı açıkken sınar.
- İstemcinin isteğini göndermek için 5 saniyesi, yanıtı okumak için de 5 saniyesi vardır. İstek başlığı 8 KiB ile sınırlıdır. İstemci kabul ettiğini bildirirse yanıt gzip ile sıkıştırılır.
- CPU kullanımı iki okuma arasındaki farktır. Bu nedenle ilk ölçüm yaklaşık yarım saniye sürer.
- Pencere aynı toplayıcıyı arka planda çalıştırır ve sonuçları en fazla 3601 örneklik bir geçmişte tutar. Her örnekte en çok 18 süreç saklanır, tam liste yalnızca son ölçüm için vardır. Uzun aralıklarda grafik her nokta için en yüksek değeri çizer, yani kısa sıçramalar kaybolmaz. Hızlar iki sayaç okumasının farkından hesaplanır, ölçülmeyen süreler grafikte boşluk olarak kalır.
- Grafikler ölçümleri düz çizgiyle birleştirir. Bütün eksenler sıfırdan başlar.
- Bellek baskısı Linux'ta `/proc/pressure/memory`, macOS'ta `sysctl`, Windows'ta düşük bellek bildirimi ile, pil durumu Linux'ta `/sys/class/power_supply`, macOS'ta `pmset`, Windows'ta `GetSystemPowerStatus` ile okunur. Bunun için ek paket kullanılmaz. Sıcaklıklar `sysinfo` ile gelir.
- Terminal görünümü [`ratatui`](https://crates.io/crates/ratatui) ile çizilir. Terminal penceresi kapandığında bir saniye içinde kendiliğinden biter.
- Canlı görünümler hiç veri taşımamış ağ arayüzlerini listelemez, macOS'ta bunlardan bir düzineden fazla bulunur. `once` ve `/metrics` hepsini yazar.
- Pencere simgeleri [Lucide](https://lucide.dev) kümesindendir ve programa gömülüdür. Lisansı `assets/icons/LICENSE` dosyasındadır.
- Süreç adları yalnızca `once --top`, `once --watch` ve pencerede görünür, `/metrics` sayfasına konmaz. Süreç argümanları gizli değer içerebileceği için hiçbir yerde gösterilmez.
- Aynı bağlama noktası iki kez görünürse yalnızca en üstteki yazılır, çünkü Prometheus yinelenen seriyi reddeder.

## Programın kendi kullanımı

Release derlemesi, Linux x86_64, 4 çekirdekli sanal makine (Intel Xeon 2.60 GHz), 3 dosya sistemi ve 4 ağ arayüzü ile 56 saniye boyunca, her programdan yaklaşık saniyede bir sayfa istenerek ölçüldü. CPU süresi `/proc/<pid>/task/*/schedstat`, bellek `/proc/<pid>/status` üzerinden okundu.

| Toplama aralığı | CPU süresi | Bir çekirdeğin payı | Bellek (RSS) |
| --- | --- | --- | --- |
| 5 saniye (varsayılan) | 0,017 s | %0,03 | 3,3 MiB |
| 1 saniye | 0,057 s | %0,10 | 3,3 MiB |

Tek toplama 1 ms'den kısa sürdü. `gui` özelliğiyle derlenen programda `serve` aynı CPU süresini, ama 7,9 MiB bellek kullandı. Değerler makineye, disk ve arayüz sayısına göre değişir. Güncel değerler `process_*` ölçümlerinden izlenebilir.

Pencerenin önceki tasarımı aynı makinede, 1280x880 boyutunda, her durumda 56 saniye ölçüldü:

| Görünüm | Bir çekirdeğin payı | Bellek (RSS) |
| --- | --- | --- |
| Panel, 1 dakikalık aralık | %5,4 | 171 MiB |
| Panel, diskten yüklenmiş dolu 1 saat | %7,4 | 168 MiB |
| Mini pencere | %1,2 | 158 MiB |

Makinede ekran kartı olmadığı için çizimi de CPU yaptı (Mesa llvmpipe), gerçek ekran kartında değerler farklı olur. Bir Apple M4 üzerinde macOS 27.3 ile yeni tasarım, geliştirme derlemesiyle ve yaklaşık 830 süreç çalışırken 2 dakika ölçüldü: 1 dakikalık aralıkta bir çekirdeğin %6,6'sını kullandı, belleği açılışta 104 MiB, sonunda 48 MiB idi. Fare pencerenin üzerinde gezerken pencere yeniden çizilir ve o sırada daha çok CPU kullanır. Bir saat boyunca açık kalan pencerede örneklerle birlikte süreç adları da saklanır, bu durumdaki bellek ölçülmedi.

## Sınırlar

- Windows'ta testler GitHub'ın Windows Server 2022 makinesinde koşar. Pencere orada ekran kartı olmadan açılıp ekran görüntüsüne bakıldı, elle kullanılmadı. Bildirim, pil ve düşük bellek uyarısı gerçek bir Windows bilgisayarda denenmedi.
- Windows'ta yük ortalaması (load average) yoktur, çünkü Windows bunu ölçmez. Bellek baskısının yalnızca iki düzeyi vardır: "normal" ve "warning". Aygıt adı olarak birimin yolu (`C:\`) yazılır. Yönetici olmadan çalışırken başka kullanıcılara ve sisteme ait bazı süreçlerin değerleri 0 görünür. Sıcaklık çoğu bilgisayarda yalnızca yöneticiye bildirilir.
- Windows'ta terminalden açılan pencere, o terminal kapatılırsa kapanır.
- macOS'ta yalnızca macOS 27.3 çalıştıran bir Apple M4 üzerinde denendi: `once`, `once --watch`, `serve`, pencere, `pmset` ve `sysctl` çağrıları. Değerler `sysctl`, `memory_pressure`, `df`, `netstat`, `ioreg` ve `ps` çıktılarıyla karşılaştırıldı. Intel sürümü gerçek bir Intel Mac'te değil, Rosetta ile denendi. Daha eski macOS sürümleri ve pille çalışma denenmedi. `osascript` ile bildirim gösterme de denenmedi.
- macOS'ta `sysinfo` her birim için bütün fiziksel diskin sayaçlarını verir. Bu yüzden disk etkinliği yalnızca başlangıç birimi ve çıkarılabilir diskler için yazılır, ikinci bir dahili disk görünmez.
- Pencere macOS'ta normal ve Retina ekranda, açık ve koyu görünümde denendi. Klavye, menü çubuğu ve düğmeler orada denendi, fareyle sürükleme ve fareyle grafikte gezinme denenmedi. Linux'ta pencerenin önceki tasarımı yalnızca X11 (Xvfb) üzerinde ve yazılımla çizen Vulkan sürücüsüyle denendi, yeni tasarım, Wayland ve gerçek ekran kartı denenmedi.
- Linux'ta ulaşılamayan bir ekran (`DISPLAY` veya `WAYLAND_DISPLAY`) artık anlaşılır bir hatayla bildirilir. Bu değişiklik ve testleri yalnızca Mac'te yazıldı, Linux'ta henüz çalıştırılmadı.
- Ölçümün başlatılamadığı hata ekranı yalnızca bilerek hata veren geçici bir derlemeyle görüldü.
- Sıcaklık, pil ve takas panelleri Linux'ta yalnızca elle hazırlanmış sistem dosyalarıyla görüldü, çünkü sanal makinede sensör, pil ve takas alanı yok. Bildirim gerçek bir masaüstünde değil, çağrıyı kaydeden sahte bir `notify-send` ile denendi.
- Pencere yalnızca açıkken ölçer. Diskten geri yüklenen anlarda süreç listesi yoktur, geçmişe bakılırken bellek baskısı, pil durumu ve tek tek sensörler gösterilmez.
- Mini pencere diğer pencerelerin üstünde kalmaya zorlanmaz ve ekran köşesine kendisi taşınmaz. Pencereleri kendisi yerleştiren masaüstlerinde boyut değişmeyebilir.
- Süreç arama alanı imleç taşıma, metin seçme ve IME ile yazmayı desteklemez.
- Süreçler sonlandırılamaz, pencere yalnızca gösterir.
- macOS'ta aynı APFS kapsayıcısındaki birimler aynı boş alanı paylaşır, örneğin `/` ve `/System/Volumes/Data` hep aynı değerleri gösterir. Bu değerleri toplamak yanıltıcı olur. Boş alan Finder'daki gibi silinebilir (purgeable) dosyaları da içerir, bu yüzden `df` çıktısından büyüktür: denemede 47,9 GiB'a karşı 42,9 GiB.
- macOS'ta kullanılabilir bellek, çekirdeğin `memory_pressure` ile yazdığı orana denktir ve sıkıştırılmış belleği kullanılmış sayar. `top` içindeki "unused" değeri yalnızca bomboş sayfaları sayar ve çok daha küçüktür.
- macOS'ta başka kullanıcılara ait süreçlerin (örneğin `root`) değerleri okunamaz. CPU ve bellekleri 0, çalışma süreleri `-` (JSON'da `null`) görünür.
- macOS bazı sıcaklık algılayıcıları için -22 °C gibi anlamsız değerler bildirir. Program bunları olduğu gibi yazar.
- macOS'ta çekirdekler numarayla listelenir, performans ve verimlilik çekirdekleri ayrılmaz.
- `once --watch` çalışırken `SIGTERM` ile sonlandırılırsa terminal ham kipte kalır, `reset` komutuyla düzeltilebilir. `Q`, `Esc` ve Ctrl-C terminali eski haline getirir.
- Linux'ta aynı diskin bind mount'u ayrı bir dosya sistemi olarak listelenir. Bütün dosya sistemlerini toplamak o diski birden fazla kez sayar. Toplam gerekiyorsa `device` etiketi başına tek değer alınabilir: `sum(max by (instance, device) (host_filesystem_size_bytes))`.
- Linux'ta `tmpfs`, `squashfs`, NFS ve CIFS gibi dosya sistemleri listelenmez. Listelenen bir dosya sistemi yanıt vermezse toplama bekler ve eski sayfa sunulmaya devam eder. Bu durum `pulse_metrics_last_collection_timestamp_seconds` ile fark edilebilir.
- Linux'ta adı geçerli UTF-8 olmayan tek bir bağlama noktası bütün dosya sistemlerinin kaybolmasına yol açar, çünkü `sysinfo` bağlama listesini okuyamayınca boş liste döndürür. Dosya sistemi bulunamadığında program stderr'e bir kez uyarı yazar, disk ölçümleri sayfada yer almaz ve diğer ölçümler sürer. İlgili bağlama noktası kaldırılınca disk ölçümleri geri gelir.
- Container içinde bellek ve CPU değerleri container sınırını değil, makineyi gösterir.
- GPU ölçümü yoktur. CPU için birikimli sayaç yerine son aralığın oranı verilir, bu yüzden iki istek arasındaki kısa sıçramalar kaçabilir.
- Kimlik doğrulama ve TLS yoktur. `--listen` ile yerel olmayan bir adres verilirse program uyarı yazar ama çalışır.
- Aynı anda dört istemci yanıtlanır, diğerleri sırada bekler. Bağlanıp istek göndermeyen her istemci bir iş parçacığını yaklaşık 5 saniye meşgul eder, bu yüzden sessiz istemci sayısı arttıkça diğer kazımalar daha çok gecikir: 20 sessiz istemciyle bir kazımanın 28 saniye beklediği ölçüldü. Prometheus'un varsayılan 10 saniyelik süresi bu durumda aşılabilir. Toplama etkilenmez.
- Her bağlantıda tek istek yanıtlanır (`Connection: close`), OpenMetrics biçimi yoktur.
- `serve` geçmiş tutmaz, yalnızca son değerleri sunar.
- Arayüz seçilmediğinde penceredeki ağ hızı, yerel döngü (`lo`) dışındaki bütün arayüzlerin toplamıdır. VPN, köprü veya container ağı varsa aynı veri birden fazla kez sayılabilir, tek arayüz seçilerek bu önlenebilir.
- Disk sayacı bildirmeyen aygıtlar (örneğin overlay) disk etkinliğinde yer almaz.
- `--listen` yalnızca IP adresi kabul eder, `localhost` gibi adlar çözülmez.

## Geliştirme

```console
$ cargo fmt --check
$ cargo clippy --locked --all-targets -- -D warnings
$ cargo test --locked
```

Pencere için son iki komuta `--features gui` eklenebilir.

Logo değişirse `node packaging/make-icon.js` PNG dosyalarını ve macOS simgesini yeniden üretir (Playwright gerekir). Yayınlama adımları [docs/YAYIN.md](docs/YAYIN.md), değişiklikler [CHANGELOG.md](CHANGELOG.md), güvenlik bildirimi [SECURITY.md](SECURITY.md) dosyasındadır.

## Lisans

[Apache-2.0](LICENSE). Kullanılan paketlerin ve simgelerin lisansları [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt) dosyasındadır.
