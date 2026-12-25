# pulse-metrics

CPU, bellek, disk ve ağ ölçümlerini toplayan küçük bir Rust programı. Üç şekilde kullanılabilir:

- `once`: o anki durumu okunur bir özet veya JSON olarak yazar ve çıkar.
- `serve`: ölçümleri düzenli aralıklarla toplar ve yerel `/metrics` adresinde Prometheus metin biçiminde sunar.
- `gui`: canlı grafikli bir pencere açar. İsteğe bağlıdır, `gui` özelliğiyle derlenmesi gerekir.

![Açık temada pencere: CPU, bellek, yük, ağ, disk etkinliği ve disk doluluğu kartları, süreçler ve çekirdekler](docs/ekran.png)

<details>
<summary>Koyu tema</summary>

![Koyu temada aynı pencere](docs/ekran-koyu.png)

</details>

Görüntüler gerçek pencereden, yapay disk ve süreçlerle hazırlanmış bir ortamda alındı.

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

`once` için iki seçenek vardır. `--top <N>` en çok CPU ve bellek kullanan 1 ile 100 arası süreci ad ve PID ile ekler. `--json` aynı ölçümleri tek satırlık JSON olarak yazar. Oranlar 0 ile 1 arasındadır, yalnızca süreçlerde bir çekirdeğin tamamı 1 sayılır. Sistemin bildirmediği değerler `null` olur.

```console
$ ./target/release/pulse-metrics once --json --top 5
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

Program Ctrl-C veya `SIGTERM` ile durdurulabilir. Çıkış kodu çalışma hatasında 1, hatalı argümanda 2 olur.

Prometheus tarafındaki ayar şöyle yazılabilir:

```yaml
scrape_configs:
  - job_name: pulse-metrics
    static_configs:
      - targets: ["127.0.0.1:9185"]
```

## Pencere

Pencere için güncel kararlı Rust gerekir (1.101 ile denendi). `gui` özelliği yüzlerce ek paket derlediği için varsayılan olarak kapalıdır. Özellik olmadan derlenmiş programda `gui` komutu nasıl kurulacağını söyleyip çıkar.

```console
$ cargo install --path . --locked --features gui
$ pulse-metrics gui
```

Ubuntu'da derlemek için `libfontconfig-dev`, `libxkbcommon-x11-dev` ve `libwayland-dev`, çalıştırmak için bir Vulkan sürücüsü (örneğin `libvulkan1` ve `mesa-vulkan-drivers`) gerekir.

Pencere saniyede bir ölçer ve son 1, 5 veya 15 dakikayı gösterir. Her kartta güncel değer ve alan grafiği vardır. Doluluk %85 ve %95'i geçince bellek ve disk kartlarında simgeli bir uyarı çıkar. Pencere genişliğine göre kartlar bir, iki veya üç sütuna dizilir. Fareyle bir grafiğin üzerine gelindiğinde bütün grafiklerde o ana ait değerler yazılır.

| Tuş | İşlev |
| --- | --- |
| `1`, `2`, `3` | 1, 5 veya 15 dakikalık aralık |
| `C`, `M` | Süreçleri CPU veya belleğe göre sıralar |
| `T` | Tema: sistem, açık, koyu |
| `Tab`, `Shift+Tab`, `Enter` | Düğmeler arasında gezer ve seçer |
| `R` | Ölçüm başlatılamadıysa yeniden dener |
| Yukarı, aşağı, `Page Up`, `Page Down` | Kaydırır |
| `Cmd+Q` / `Ctrl+Q`, `Cmd+W` / `Ctrl+W` | Programı kapatır |

## Ölçümler

| Ad | Tür | Etiketler |
| --- | --- | --- |
| `host_load1`, `host_load5`, `host_load15` | gauge | |
| `host_uptime_seconds` | gauge | |
| `host_cpu_usage_ratio` (0 ile 1 arası) | gauge | `cpu` |
| `host_memory_total_bytes`, `host_memory_available_bytes` | gauge | |
| `host_swap_total_bytes`, `host_swap_free_bytes` | gauge | |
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
- İstemcinin isteğini göndermek için 5 saniyesi, yanıtı okumak için de 5 saniyesi vardır. İstek başlığı 8 KiB ile sınırlıdır.
- CPU kullanımı iki okuma arasındaki farktır. Bu nedenle ilk ölçüm yaklaşık yarım saniye sürer.
- Pencere aynı toplayıcıyı arka planda çalıştırır ve sonuçları en fazla 901 örneklik bir geçmişte tutar. Hızlar iki sayaç okumasının farkından hesaplanır, ölçülmeyen süreler grafikte boşluk olarak kalır.
- Grafik eğrileri komşu iki ölçümün arasında kalır, yani yumuşatma olmayan bir tepe veya çukur göstermez.
- Pencere simgeleri [Lucide](https://lucide.dev) kümesindendir ve programa gömülüdür. Lisansı `assets/icons/LICENSE` dosyasındadır.
- Süreç adları yalnızca `once --top` ve pencerede görünür, `/metrics` sayfasına konmaz. Süreç argümanları gizli değer içerebileceği için hiçbir yerde gösterilmez.
- Aynı bağlama noktası iki kez görünürse yalnızca en üstteki yazılır, çünkü Prometheus yinelenen seriyi reddeder.

## Programın kendi kullanımı

Release derlemesi, Linux x86_64, 4 çekirdekli sanal makine (Intel Xeon 2.60 GHz), 3 dosya sistemi ve 4 ağ arayüzü ile 56 saniye boyunca, her programdan yaklaşık saniyede bir sayfa istenerek ölçüldü. CPU süresi `/proc/<pid>/task/*/schedstat`, bellek `/proc/<pid>/status` üzerinden okundu.

| Toplama aralığı | CPU süresi | Bir çekirdeğin payı | Bellek (RSS) |
| --- | --- | --- | --- |
| 5 saniye (varsayılan) | 0,015 s | %0,03 | 2,8 MiB |
| 1 saniye | 0,051 s | %0,09 | 2,8 MiB |

Tek toplama 1 ms'den kısa sürdü. `gui` özelliğiyle derlenen programda `serve` aynı CPU süresini, ama 7,4 MiB bellek kullandı. Değerler makineye, disk ve arayüz sayısına göre değişir. Güncel değerler `process_*` ölçümlerinden izlenebilir.

Pencere aynı makinede, 1200x760 boyutunda ve 1 dakikalık aralık seçiliyken 56 saniye ölçüldü: bir çekirdeğin %4,1'i ve 157 MiB bellek. Makinede ekran kartı olmadığı için çizimi de CPU yaptı (Mesa llvmpipe), gerçek ekran kartında değerler farklı olur. Pencere fare üzerinde gezerken yeniden çizildiği için o sırada daha çok CPU kullanır.

## Sınırlar

- **macOS'ta denenmedi.** Program ve pencere `aarch64-apple-darwin` hedefi için yalnızca `cargo clippy` denetiminden geçti. Pencere denetiminde `gpui_platform_apple` paketinin Linux'ta üretmediği gölgelendirici dosyası boş olarak eklendi, yani gölgelendiriciler denetlenmedi. Bir Mac'te bağlanmadı, çalıştırılmadı ve kaynak kullanımı ölçülmedi.
- macOS'ta `sysinfo` her birim için bütün fiziksel diskin sayaçlarını verir. Bu yüzden disk etkinliği yalnızca başlangıç birimi ve çıkarılabilir diskler için yazılır, ikinci bir dahili disk görünmez.
- Pencere yalnızca Linux'ta X11 (Xvfb) üzerinde ve yazılımla çizen Vulkan sürücüsüyle denendi. Wayland, gerçek ekran kartı ve sistem temasının değişmesi denenmedi. `DISPLAY` yanlışsa GPUI anlaşılır bir ileti yazar ama program panikle kapanır.
- Ölçümün başlatılamadığı hata ekranı yalnızca bilerek hata veren geçici bir derlemeyle görüldü.
- Pencerede süreç arama yoktur, en çok kaynak kullanan 10 süreç listelenir.
- Pencere yalnızca açıkken ölçer, geçmişi kapanınca silinir.
- APFS birimleri aynı alanı paylaştığı için macOS'ta birimlerin boş alanlarını toplamak yanıltıcı olabilir.
- Linux'ta aynı diskin bind mount'u ayrı bir dosya sistemi olarak listelenir. Bütün dosya sistemlerini toplamak o diski birden fazla kez sayar. Toplam gerekiyorsa `device` etiketi başına tek değer alınabilir: `sum(max by (instance, device) (host_filesystem_size_bytes))`.
- Linux'ta `tmpfs`, `squashfs`, NFS ve CIFS gibi dosya sistemleri listelenmez. Listelenen bir dosya sistemi yanıt vermezse toplama bekler ve eski sayfa sunulmaya devam eder. Bu durum `pulse_metrics_last_collection_timestamp_seconds` ile fark edilebilir.
- Linux'ta adı geçerli UTF-8 olmayan tek bir bağlama noktası bütün dosya sistemlerinin kaybolmasına yol açar, çünkü `sysinfo` bağlama listesini okuyamayınca boş liste döndürür. Dosya sistemi bulunamadığında program stderr'e bir kez uyarı yazar, disk ölçümleri sayfada yer almaz ve diğer ölçümler sürer. İlgili bağlama noktası kaldırılınca disk ölçümleri geri gelir.
- Container içinde bellek ve CPU değerleri container sınırını değil, makineyi gösterir.
- Sıcaklık ve GPU ölçümü yoktur. CPU için birikimli sayaç yerine son aralığın oranı verilir, bu yüzden iki istek arasındaki kısa sıçramalar kaçabilir.
- Kimlik doğrulama ve TLS yoktur. `--listen` ile yerel olmayan bir adres verilirse program uyarı yazar ama çalışır.
- Aynı anda dört istemci yanıtlanır, diğerleri sırada bekler. Bağlanıp istek göndermeyen her istemci bir iş parçacığını yaklaşık 5 saniye meşgul eder, bu yüzden sessiz istemci sayısı arttıkça diğer kazımalar daha çok gecikir: 20 sessiz istemciyle bir kazımanın 28 saniye beklediği ölçüldü. Prometheus'un varsayılan 10 saniyelik süresi bu durumda aşılabilir. Toplama etkilenmez.
- Her bağlantıda tek istek yanıtlanır (`Connection: close`), sıkıştırma ve OpenMetrics biçimi yoktur.
- `serve` geçmiş tutmaz, yalnızca son değerleri sunar.
- Penceredeki ağ hızı, yerel döngü (`lo`) dışındaki bütün arayüzlerin toplamıdır. VPN, köprü veya container ağı varsa aynı veri birden fazla kez sayılabilir.
- Disk sayacı bildirmeyen aygıtlar (örneğin overlay) disk etkinliğinde yer almaz.
- `--listen` yalnızca IP adresi kabul eder, `localhost` gibi adlar çözülmez.

## Geliştirme

```console
$ cargo fmt --check
$ cargo clippy --locked --all-targets -- -D warnings
$ cargo test --locked
```

Pencere için son iki komuta `--features gui` eklenebilir.
