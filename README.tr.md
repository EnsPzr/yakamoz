<p align="center">
  <img src="assets/logo.svg" width="120" alt="Yakamoz logosu">
</p>

<h1 align="center">Yakamoz</h1>

<p align="center">
  <b>Bütün monitörlerinin parlaklığını sistem tepsisinden ayarla.</b><br>
  macOS · Windows · Linux — Rust ile yazıldı — hiçbir veri toplamaz.
</p>

<p align="center">
  <a href="README.md">English</a>
</p>

---

> **yakamoz** — Gece, ay ışığının denizde oluşturduğu parıltı.

Yakamoz menü çubuğunda ya da sistem tepsisinde durur. Tıkladığında küçük bir panel açılır.
Panelde bağlı her ekran için, yani dizüstünün kendi ekranı ve tüm harici monitörler için,
bir slider vardır. Slider'ı sürükleyebilir ya da üzerinde fare tekerleğini çevirebilirsin.
En üstteki slider bütün ekranları birden ayarlar.

<p align="center">
  <img src="assets/screenshot-tr.png" width="320" alt="Yakamoz parlaklık paneli">
</p>

## Özellikler

- **Her ekrana bir slider**: sürükle, üzerinde herhangi bir yere tıkla ya da fare
  tekerleği veya trackpad ile kaydır (her adım %2).
- **Tıklamadan önce gör**: slider'ın üstüne gelince imlecin olduğu noktanın yüzdesi bir
  balonda görünür. Sürüklerken balon tutamacın üstünde durur.
- **Hepsi birden**: *Tüm ekranlar* slider'ı bütün ekranları birlikte ayarlar.
- **Parlaklık tuşları fareyi takip eder**: klavyedeki parlaklık tuşlarına bastığında
  imlecin olduğu ekran değişir ve o ekranın alt kısmında bir gösterge (ikon + yüzde) belirir.
  Bkz. [Klavye](#klavye).
- **Ayarlar sağ tıkta**: oturum açılışında başlat, yenile, çıkış.
- **Her işletim sisteminde yerel**: Electron yok, web view yok, küçük tek bir dosya.
- **Tak-çıkar algılama**: bir monitör takıp çıkardığında slider'ı birkaç saniye içinde
  panele eklenir ya da kaldırılır, panel açıkken bile. Yeniden başlatmak gerekmez.
- **Gerçek değerleri okur**: paneli her açtığında değerler yeniden okunur,
  monitörün kendi tuşlarıyla yaptığın değişiklikler de görünür.
- **Oturum açılışında başlat**: isteğe bağlı, işletim sisteminin kendi yöntemiyle.
- **35 dil**: işletim sisteminin dilinde açılır, bkz. [Diller](#diller).
- **Türkiye'de yapıldı** 🇹🇷: panelin alt kısmında hangi dilde olursa olsun Türk bayrağı
  bulunur.
- **Gizlilik odaklı**: aşağıya bak.

## Klavye

| Platform | Tuşlar | Not |
|---|---|---|
| **macOS** | parlaklık tuşları (☼ / ☼) · %1'lik adımlar için Shift+Option | Yakamoz tuşları macOS'tan devralır. Bir kez **Erişilebilirlik** izni gerekir; panel ve menü *İzin vermek için tıkla* seçeneği sunar. |
| **Windows** | **Ctrl+Alt+PageUp / PageDown** | Laptoplarda parlaklık tuşlarını donanım işler ve tuş olayı uygulamalara ulaşmaz, bu yüzden kısayol kullanılır. |
| **Linux** | **Ctrl+Alt+PageUp / PageDown** | X11 oturumlarında çalışır. Wayland, uygulamaların global kısayol tanımlamasına izin vermez. |

Her basışta imlecin olduğu ekranın parlaklığı %5 değişir ve o ekranın alt kısmında Yakamoz
ikonu ile yeni yüzdeyi gösteren hafif saydam bir gösterge belirir. Tuşlar paneldeki *Parlaklık
tuşları* satırında da görünür.

## Gizlilik

Yakamoz **asla veri toplamaz ve içinde hiçbir ağ kodu yoktur**: telemetri, analitik, çökme
raporu ya da güncelleme kontrolü bulunmaz. Bir HTTP kütüphanesi bile içermez. Herhangi bir
platformda bağımlılık ağacına ağ kütüphanesi girerse [CI kontrolü](scripts/check-no-network.sh)
build'i kırar.

Yakamoz'un bilgisayarında dokunduğu şeyler sadece şunlar:

| Ne | Neden |
|---|---|
| Ekranların (DDC/CI, işletim sisteminin parlaklık API'si) | parlaklığı okumak ve ayarlamak için |
| Oturum açılış kaydı (LaunchAgent / `Run` kayıt defteri anahtarı / XDG autostart) | sadece *Oturum açılışında başlat* açıksa |
| macOS Erişilebilirlik izni | sadece parlaklık tuşlarını yakalamak için; diğer bütün tuşlar ve olaylar dokunulmadan geçer, hiçbir şey kaydedilmez |
| Tarayıcın | sadece menüde *Kaynak kodu*'na tıkladığında |

Ayar dosyası yok, diske log yazılmıyor.

## Diller

Yakamoz **35 dil** konuşur ve işletim sisteminin dilini kullanır. Listede olmayan bir
dilde İngilizce açılır:

| | |
|---|---|
| **Latin alfabesi** | English · Türkçe · Azərbaycan dili · Deutsch · Français · Español · Português · Italiano · Català · Română · Nederlands · Svenska · Dansk · Norsk bokmål · Suomi · Eesti · Latviešu · Lietuvių · Polski · Čeština · Slovenčina · Magyar · Slovenščina · Hrvatski · Srpski (latinica) · Oʻzbekcha · Bahasa Indonesia · Bahasa Melayu · Tiếng Việt |
| **Kiril alfabesi** | Русский · Українська · Български · Српски · Қазақ тілі |
| **Yunan alfabesi** | Ελληνικά |

İşletim sisteminin dilini değiştirmeden başka bir dili denemek için:
`YAKAMOZ_LANG=de yakamoz` (dil kodlarını `yakamoz --languages` listeler). Çeviriler
[`src/i18n.rs`](src/i18n.rs) dosyasında. Düzeltmeler ve yeni diller memnuniyetle karşılanır.
Her metnin gömülü fontla çizilebildiğini bir test kontrol eder. Çince, Japonca, Korece ve
sağdan sola yazılan diller (Arapça, İbranice, Farsça) ek font ve metin şekillendirme
gerektirdiği için yol haritasında.

## Nasıl çalışır

| Platform | Dahili / Apple ekranlar | Harici monitörler |
|---|---|---|
| **macOS** | `DisplayServices` (dahili ekran, Studio Display, Pro Display XDR) | I²C üzerinden DDC/CI (Apple Silicon ve Intel) |
| **Windows** | `IOCTL_VIDEO_*_DISPLAY_BRIGHTNESS` | Monitor Configuration API üzerinden DDC/CI |
| **Linux** | systemd-logind ile `/sys/class/backlight` (root gerekmez) | `/dev/i2c-*` üzerinden DDC/CI |

Harici monitörün **DDC/CI** desteklemesi gerekir. Neredeyse hepsi destekler, bazılarında
monitörün kendi menüsünden açmak gerekir. Televizyonlar ve bazı dock'lar ya da adaptörler
DDC sinyalini iletmez.

## Kurulum

En son sürümü [Releases](https://github.com/EnsPzr/yakamoz/releases) sayfasından indir.

| Platform | Dosya |
|---|---|
| macOS (Apple Silicon + Intel) | `yakamoz-<sürüm>-macos-universal.dmg` |
| Windows 10/11 (x64) | `yakamoz-<sürüm>-windows-x64.exe` |
| Linux (x64) | `yakamoz-<sürüm>-linux-x64` (çalıştırılabilir dosya) ya da `…-linux-x64.tar.gz` (masaüstü kısayolu ve ikonla) |

### macOS

`.dmg` dosyasını aç ve **Yakamoz**'u **Applications** klasörüne sürükle. Uygulama henüz
notarize edilmediği için ilk açılışta uygulamaya sağ tıklayıp **Aç** de ya da şunu çalıştır:

```sh
xattr -dr com.apple.quarantine /Applications/Yakamoz.app
```

### Windows

`yakamoz-<sürüm>-windows-x64.exe` dosyasını çalıştır. Tek parça, taşınabilir bir dosya,
kurulum gerekmez. Dosya henüz imzalı olmadığı için SmartScreen uyarı verebilir:
**Ek bilgi → Yine de çalıştır**.

### Linux

En hızlısı: çalıştırılabilir dosyayı indir ve `chmod +x yakamoz-*-linux-x64 && ./yakamoz-*-linux-x64` ile çalıştır.

Uygulama menüsünde kısayolu ve ikonuyla kurmak için `.tar.gz` dosyasını kullan:

```sh
tar xzf yakamoz-<sürüm>-linux-x64.tar.gz && cd yakamoz-*-linux-x64
install -Dm755 yakamoz ~/.local/bin/yakamoz
install -Dm644 yakamoz.desktop ~/.local/share/applications/yakamoz.desktop
install -Dm644 yakamoz.svg ~/.local/share/icons/hicolor/scalable/apps/yakamoz.svg
```

Çalışmak için GTK 3 ve bir AppIndicator kütüphanesi (`libayatana-appindicator3-1`) gerekir.
GNOME'da tepsi ikonlarını görmek için *AppIndicator and KStatusNotifierItem Support*
eklentisini aç.

**Linux'ta harici monitörler** için `/dev/i2c-*` erişimi gerekir:

```sh
sudo cp 60-yakamoz-i2c.rules /etc/udev/rules.d/
sudo groupadd --system i2c 2>/dev/null; sudo usermod -aG i2c "$USER"
echo i2c-dev | sudo tee /etc/modules-load.d/i2c-dev.conf
sudo modprobe i2c-dev && sudo udevadm trigger
# oturumu kapatıp yeniden aç
```

## Kaynaktan derleme

Rust 1.92 veya üstü gerekir.

```sh
git clone https://github.com/EnsPzr/yakamoz && cd yakamoz
cargo build --release
./target/release/yakamoz
```

Linux derleme bağımlılıkları (Debian/Ubuntu):

```sh
sudo apt install libgtk-3-dev libayatana-appindicator3-dev libxdo-dev libudev-dev
```

### Komut satırı

```sh
yakamoz --list          # bulunan ekranları ve parlaklıklarını yazdırır
yakamoz --languages     # arayüz dillerini listeler; YAKAMOZ_LANG=<kod> ile seçilir
RUST_LOG=info yakamoz   # tanılama çıktısıyla çalıştırır
```

### Paketleme ve ikonlar

```sh
scripts/package-macos.sh   # dist/Yakamoz.app + dist/yakamoz-<sürüm>-macos-<mimari>.dmg
scripts/make-icons.sh      # assets/icons/* (.icns, .ico, PNG) dosyalarını src/logo.rs'ten üretir
```

## Sürüm çıkarma

`main`'e push'lamak hiçbir şeyi tetiklemez. Derleme sadece sürüm tag'lerinde yapılır:

```sh
# 1. Cargo.toml'daki `version`'ı artır, commit'le
git tag v0.1.0
git push origin v0.1.0
```

Ardından [Release iş akışı](.github/workflows/release.yml) bütün kontrolleri çalıştırır
(format, clippy, testler, tüm platformlarda ağ kütüphanesi kontrolü). Sonra macOS `.dmg`,
Windows `.exe` ve Linux çalıştırılabilir dosyasını bir GitHub sürümüne ekler. Kontroller
Actions sekmesinden elle de başlatılabilir (*CI → Run workflow*).

## Yol haritası

- Global klavye kısayolları
- Doğrudan tepsi ikonu üzerinde fare tekerleğiyle ayar
- İşletim sistemine uyan açık tema
- Çince, Japonca, Korece ve sağdan sola yazılan diller
- Kontrast ve ses (DDC/CI) kontrolü
- İmzalı ve notarize sürümler, Homebrew, winget ve Flathub paketleri

## Katkı

Issue ve pull request'ler memnuniyetle karşılanır. Çalışmayan monitör bildirimleri özellikle
çok işe yarar. Lütfen `RUST_LOG=info yakamoz --list` çıktısını da ekle.

Her katkı gizlilik sözüne uymak zorundadır: **ağ erişimi yok, veri toplama yok.**

## Sorumluluk reddi

Yakamoz'u kullanmadan önce lütfen oku.

- **Garanti yok.** Yakamoz, [MIT Lisansı](LICENSE)'nda belirtildiği gibi **"olduğu
  gibi"** ve hiçbir garanti verilmeden sunulan ücretsiz bir yazılımdır. **Kullanım riski
  tamamen sana aittir.**
- **Donanım ayarlarını değiştirir.** Yakamoz monitörlerine DDC/CI komutları gönderir ve
  işletim sisteminin parlaklık API'lerini kullanır. Monitörler, dizüstü bilgisayarlar,
  ekran kartları, dock'lar ve adaptörler dahil olmak üzere, kullanımından doğabilecek
  doğrudan ya da dolaylı hiçbir hasar, arıza, veri kaybı veya zarardan geliştiriciler ve
  katkıda bulunanlar **sorumlu tutulamaz**.
- **Monitör belleğinin yıpranması.** Birçok monitör parlaklık değerini, yazma ömrü sınırlı
  olan kalıcı bir dahili belleğe kaydeder. Yakamoz hızlı slider hareketlerini mümkün olan
  en az sayıda yazmaya indirir, yine de çok sık yapılan değişiklikler bu yıpranmaya katkıda
  bulunabilir.
- **Çok düşük parlaklık.** %0'da ya da ona yakın değerlerde bazı ekranlar neredeyse
  tamamen kararır. Monitörün kendi tuşlarıyla, işletim sisteminin parlaklık tuşlarıyla ya
  da başka bir ekrandan slider'ı geri çekerek her zaman eski haline getirebilirsin.
- **Firmware farklılıkları.** DDC/CI desteği monitörden monitöre değişir. Bazı monitörler
  komutları yok sayar, bazıları yanlış değer bildirir, birkaçının hatalı firmware'i komut
  aldığında tuhaf davranabilir. Sorun görürsen monitörün menüsünden DDC/CI'ı kapat.
- **Belgelenmemiş API'ler.** macOS'ta dahili ekran ve Apple ekranları, Apple'ın belgelenmemiş
  (private) `DisplayServices` framework'ü ile kontrol edilir. Herhangi bir macOS
  güncellemesinden sonra değişebilir ya da çalışmayı bırakabilir.
- **Bağlantı yok.** Yakamoz bağımsız bir projedir. Apple, Microsoft, Dell, LG ya da başka
  herhangi bir üreticiyle bağlantısı yoktur, onlar tarafından onaylanmamış veya
  desteklenmemiştir. Tüm ürün adları ve ticari markalar sahiplerine aittir ve yalnızca
  donanımı tanımlamak için kullanılır.
- **Sağlık ürünü değildir.** Yakamoz tıbbi ya da göz sağlığıyla ilgili hiçbir iddiada
  bulunmaz.
- **İmzasız sürümler.** Hazır sürümler henüz kod imzalı ya da notarize değildir. Onları
  yalnızca bu deponun [Releases sayfasından](https://github.com/EnsPzr/yakamoz/releases)
  indir ya da kaynaktan kendin derle.

## Lisans

[MIT](LICENSE). Uygulamaya gömülü font: [Inter](https://github.com/rsms/inter), SIL Open Font
License ([assets/fonts/OFL.txt](assets/fonts/OFL.txt)).
