# pulse-metrics

CPU, bellek, disk ve ağ ölçümlerini toplayan küçük bir Rust programı. İki şekilde kullanılabilir:

- `once`: o anki durumu okunur bir özet olarak yazar ve çıkar.
- `serve`: ölçümleri düzenli aralıklarla toplar ve yerel `/metrics` adresinde Prometheus metin biçiminde sunar.

## Çalıştırma

Derlemek için Rust 1.95 veya üstü gerekir.

```console
$ cargo build --release --locked
$ ./target/release/pulse-metrics once
CPU      0.5% busy on 4 logical CPUs
Memory   15.3 GiB available of 15.7 GiB
Swap     none
Disks
  /  59.4 GiB available of 252.0 GiB (ext4)
Network (totals since the interface came up)
  eth0  received 50.6 MiB, transmitted 1.1 MiB, errors 0
  lo  received 47.5 MiB, transmitted 47.5 MiB, errors 0
Agent    0.00 s CPU time, 2.6 MiB resident memory
```

(Çıktı kısaltılmıştır.)

```console
$ ./target/release/pulse-metrics serve
listening on http://127.0.0.1:9185/metrics, collecting every 5s

$ curl -s http://127.0.0.1:9185/metrics | grep receive_bytes
# HELP host_network_receive_bytes_total Bytes received.
# TYPE host_network_receive_bytes_total counter
host_network_receive_bytes_total{interface="eth0"} 53092912
host_network_receive_bytes_total{interface="lo"} 49807499
```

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

## Ölçümler

| Ad | Tür | Etiketler |
| --- | --- | --- |
| `host_cpu_usage_ratio` (0 ile 1 arası) | gauge | `cpu` |
| `host_memory_total_bytes`, `host_memory_available_bytes` | gauge | |
| `host_swap_total_bytes`, `host_swap_free_bytes` | gauge | |
| `host_filesystem_size_bytes`, `host_filesystem_available_bytes` | gauge | `device`, `fstype`, `mountpoint` |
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
- Aynı bağlama noktası iki kez görünürse yalnızca en üstteki yazılır, çünkü Prometheus yinelenen seriyi reddeder.

## Programın kendi kullanımı

Release derlemesi, Linux x86_64, 4 çekirdekli sanal makine (Intel Xeon 2.60 GHz), 3 dosya sistemi ve 4 ağ arayüzü ile 56 saniye boyunca, her programdan yaklaşık saniyede bir sayfa istenerek ölçüldü. CPU süresi `/proc/<pid>/task/*/schedstat`, bellek `/proc/<pid>/status` üzerinden okundu.

| Toplama aralığı | CPU süresi | Bir çekirdeğin payı | Bellek (RSS) |
| --- | --- | --- | --- |
| 5 saniye (varsayılan) | 0,013 s | %0,02 | 2,8 MiB |
| 1 saniye | 0,045 s | %0,08 | 2,8 MiB |

Tek toplama yaklaşık 0,5 ms sürdü. Değerler makineye, disk ve arayüz sayısına göre değişir. Güncel değerler `process_*` ölçümlerinden izlenebilir.

## Sınırlar

- **macOS'ta denenmedi.** Kod `aarch64-apple-darwin` hedefi için `cargo clippy` denetiminden geçiyor, ancak bir Mac'te bağlanmadı, çalıştırılmadı ve kaynak kullanımı ölçülmedi. Platforma özgü okumaları `sysinfo` yapar, bu repoda platforma özgü kod yoktur.
- APFS birimleri aynı alanı paylaştığı için macOS'ta birimlerin boş alanlarını toplamak yanıltıcı olabilir.
- Linux'ta aynı diskin bind mount'u ayrı bir dosya sistemi olarak listelenir. Bütün dosya sistemlerini toplamak o diski birden fazla kez sayar. Toplam gerekiyorsa `device` etiketi başına tek değer alınabilir: `sum(max by (instance, device) (host_filesystem_size_bytes))`.
- Linux'ta `tmpfs`, `squashfs`, NFS ve CIFS gibi dosya sistemleri listelenmez. Listelenen bir dosya sistemi yanıt vermezse toplama bekler ve eski sayfa sunulmaya devam eder. Bu durum `pulse_metrics_last_collection_timestamp_seconds` ile fark edilebilir.
- Linux'ta adı geçerli UTF-8 olmayan tek bir bağlama noktası bütün dosya sistemlerinin kaybolmasına yol açar, çünkü `sysinfo` bağlama listesini okuyamayınca boş liste döndürür. Dosya sistemi bulunamadığında program stderr'e bir kez uyarı yazar, disk ölçümleri sayfada yer almaz ve diğer ölçümler sürer. İlgili bağlama noktası kaldırılınca disk ölçümleri geri gelir.
- Container içinde bellek ve CPU değerleri container sınırını değil, makineyi gösterir.
- Disk okuma/yazma hızı, yük ortalaması, sıcaklık ve süreç listesi yoktur. CPU için birikimli sayaç yerine son aralığın oranı verilir, bu yüzden iki istek arasındaki kısa sıçramalar kaçabilir.
- Kimlik doğrulama ve TLS yoktur. `--listen` ile yerel olmayan bir adres verilirse program uyarı yazar ama çalışır.
- Aynı anda dört istemci yanıtlanır, diğerleri sırada bekler. Bağlanıp istek göndermeyen her istemci bir iş parçacığını yaklaşık 5 saniye meşgul eder, bu yüzden sessiz istemci sayısı arttıkça diğer kazımalar daha çok gecikir: 20 sessiz istemciyle bir kazımanın 28 saniye beklediği ölçüldü. Prometheus'un varsayılan 10 saniyelik süresi bu durumda aşılabilir. Toplama etkilenmez.
- Her bağlantıda tek istek yanıtlanır (`Connection: close`), sıkıştırma ve OpenMetrics biçimi yoktur.
- Ölçümler saklanmaz, program yalnızca son değerleri tutar.
- `--listen` yalnızca IP adresi kabul eder, `localhost` gibi adlar çözülmez.

## Geliştirme

```console
$ cargo fmt --check
$ cargo clippy --locked --all-targets -- -D warnings
$ cargo test --locked
```
