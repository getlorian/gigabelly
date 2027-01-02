# Geliştirici notları

[English](development.md) · [README](../README.tr.md)

Motor Rust ile, pencere Tauri 2 ile, arayüz Svelte 5 ile yazıldı.

## Çalıştırma

Gerekenler: Node 20+, [Rust](https://rustup.rs). Windows'ta ayrıca Visual Studio C++ Build Tools.

```sh
npm run setup     # bir kez
npm run dev       # uygulamayı geliştirme modunda aç
npm run build     # kurulum paketi üret (target/release/bundle)
npm test          # bütün testler
npm run ui        # yalnızca arayüz, tarayıcıda, sahte veriyle
```

Mac'te `npm run build` DMG aşamasında Finder izni isterse: `CI=true npm run build`.

## Yapı

| Klasör | İçerik |
|---|---|
| `crates/core` | Motor: tarama, arama, kopya bulma, temizlik kuralları, güvenlik |
| `crates/cli` | `belly` komutu: sunucular ve betikler için, salt okunur |
| `src-tauri` | Masaüstü kabuğu, arayüzün çağırabildiği komutlar |
| `ui` | Arayüz |

### Marka rengini değiştirmek

`ui/src/brand.ts` içindeki `BRAND` satırını değiştir. Düğmeler, bağlantılar ve Belly'nin bütün tonları ondan türer. Uygulama simgesi ve HTML raporunun rengi için ardından `npm run icon` çalıştır. macOS widget'ındaki çubuğun rengi ayrıca `src-tauri/widget/DiskView.swift` içinde yazar.

Anlam taşıyan renkler `ui/src/app.css` içinde ve marka renginden bağımsızdır: kalıcı silme (`--danger`), temizlenebilir (`--pickle`), klasörler ve dosya türleri. Metinde ad `GigaBelly`, logoda `gigabelly` yazılır.

### Yazı tipleri

Üç ses var, hepsi `ui/src/app.css` başında:

- `--logo` (DynaPuff): yalnızca logo
- `--display` (Nunito): başlıklar, büyük sayılar (`.figure`), Belly'nin sözleri (`.voice`)
- `--ui` (Mac'te sistem yazısı, Windows'ta Geist): liste, menü, düğme, dosya adı ve yolu

Yazı boyutları da oradaki dokuz basamaklı ölçekten seçilir.

### Maskotu değiştirmek

`ui/src/mascot/` içine `MascotProps` alan bir bileşen yaz (`fullness`, `mood`, `pokes`), `index.ts` içindeki `MASCOTS` listesine bir satır ekle. Birden fazla maskot varsa ayarlarda seçim kendiliğinden görünür.

Belly'nin davranışları `ui/src/mascot/moves.ts` içindeki listelerde. Yeni bir tepki ya da sahne eklemek için listeye bir öğe eklemek yeter. Berenin fiziği `hat.ts`, tutup fırlatma `ui/src/lib/fling.ts`, silme düğmesine ve senin yokluğuna tepkisi `ui/src/lib/whims.svelte.ts` içinde. Kışın yağan karın tarihleri `ui/src/lib/season.svelte.ts` içindeki `FROM` ve `TO`, karın davranışı `snow.ts` içinde. Yılbaşı gösterisinin zamanlaması `ui/src/mascot/moves.ts` içindeki `SHOW`; her yıl oynar: gece yarısı ya da en az bir tarama varsa 1-7 Ocak arasındaki ilk açılışta. Havai fişekler o yılı yazar. Denemek için `npm run ui` adresine `#scan&now=2030-01-01T10:00:00` ekle, yıl istediğin gibi olabilir.

### README görselleri

`docs/` içindeki resimler uygulamadaki Belly'den üretilir (`ui/src/art/Art.svelte`). Yenilemek için `npm run ui` açıkken `tools/record-art.sh` çalıştır. Yalnızca Mac'te.

Ekran görüntüleri (`map`, `diet`, `confirm`, `check`) önizlemenin uydurma verilerini gösterir, pencere 1180'e 780 nokta. Her biri iki temada da var, koyu olanın adında `-dark` geçer. Örneğin `#scan&view=map&lang=tr&theme=dark` adresini kar kapalıyken ya da `&now=2026-10-15T10:00:00` gibi kış dışı bir tarihle aç.

### Üçüncü taraf lisansları

Bir bağımlılığı değiştirdikten sonra `npm run licenses` çalıştır. Paketlerin içine giren `THIRD_PARTY_LICENSES.txt` dosyasını yeniden yazar.

### Menü çubuğu penceresi ve bildirimler

Menü çubuğundaki ya da saatin yanındaki simgenin penceresi ayrı bir sayfadır (`ui/glance.html`, `src-tauri/src/glance.rs`). Sayıları gösterir ve son taramayı yineleyebilir. Arkasındaki camı sistem çizer. Sayfanın saydam olması için `macOSPrivateApi` gerekir. İçindeki öbür düğmeler ve bildirime tıklamak (`notices.rs`), ana pencereden bir sayfa açmasını ister. Sayfalar `watch.rs` içindeki `Visit` listesindedir. Tarayıcıda görmek için `npm run ui` açıkken `/glance.html#scan` adresine git. Sistem uygulama paketi istediği için Mac'te `npm run dev` ile bildirim çıkmaz.

### Widget

macOS widget'ı `src-tauri/widget` içinde küçük bir Swift programıdır. `npm run build` onu `tools/widget.sh` ile derleyip uygulamanın içine koyar, bunun için Xcode komut satırı araçları gerekir. Korumalı alanda (sandbox) çalışır, yalnızca sistem diskinin boş alanını okur ve uygulamadan bilgi almaz. İçindeki Belly resimlerini `npm run icon` üretir. `npm run dev` ile çalışmaz.

### Mac paketini imzalamak

`npm run build` geçici (ad hoc) imza atar, kendi bilgisayarın için yeterlidir. Yayın için `APPLE_SIGNING_IDENTITY` değişkenine anahtar zincirindeki Developer ID Application sertifikasını yaz. Uygulama hardened runtime ile çalışır. `src-tauri/entitlements.plist` içindeki tek istisna, Finder'dan çöpü boşaltmasını istemesini sağlar.

`tools/release-mac.sh` hepsini yapar: uygulamayı ve `belly` komutunu iki işlemci için derler, imzalar ve Apple'a onaylatır. Bunun için `xcrun notarytool store-credentials gigabelly` ile bir kez giriş kaydedilmiş olmalı. Dosyalar `target/release-mac` klasörüne çıkar.

### Güncellemeler

Kullanıcı Güncelle'ye basınca uygulama yeni sürümü kendisi kurar. Bunun için son GitHub sürümündeki `latest.json` dosyasını okur ve paketin imzasını denetler. Bu imza Apple'ın ve Microsoft'un imzalarından ayrıdır.

Bir kez: `npx tauri signer generate -w ~/.tauri/gigabelly.key` çalıştır, açık anahtarı `src-tauri/tauri.conf.json` içindeki `plugins.updater.pubkey` alanına yaz. Gizli anahtarı ve parolasını depoya koyma, yedekle. Kaybolurlarsa kurulu uygulamalar bir daha güncellenemez.

Her sürümde:

1. `tools/release-mac.sh` çalıştır.
2. GitHub iş akışının ürettiği aynı sürümün paketlerini (Windows kurucusu, Windows ve Linux için `belly` komutu) `target/release-mac/<sürüm>` klasörüne kopyala.
3. `TAURI_SIGNING_PRIVATE_KEY_PATH` ve `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` değişkenlerini ayarla, `node tools/release-update.mjs` çalıştır.
4. Sürümü `v<sürüm>` etiketiyle taslak olarak aç, klasördeki `.sig` dışındaki bütün dosyaları yükle, en son yayımla. Sürüm herkese açıldığı anda uygulama onu görür.
5. [homebrew-tap](https://github.com/getlorian/homebrew-tap) deposundaki `Casks/gigabelly.rb` dosyasında `version` ve `sha256` satırlarını yeni `.dmg` dosyasına göre değiştir. Özet `SHA256SUMS` içinde.
6. winget için [winget-pkgs](https://github.com/microsoft/winget-pkgs) deposuna, `manifests/l/Lorian/GigaBelly` altına yeni sürümü ekleyen bir pull request gönder. Windows kurucusunun adresi ve sağlama toplamı gerekir.

### Şaka ve kural eklemek

- Metinler ve Belly'nin inkârları: `ui/src/lib/i18n.ts`
- Başarımlar: `ui/src/lib/achievements.ts`
- Temizlik kuralları: `crates/core/src/rules.rs`

## Güvenlik kuralları

1. Arayüz silinecek bir dosya yolu gönderemez. Yalnızca öğe numaralarını, hangi taramaya ait olduklarını ve onaylanan planın tek kullanımlık anahtarını gönderir. Tarama değiştiyse eski numaralar geçmez.
2. Kalıcı silme yoktur, her şey sistemin çöp kutusuna gider. İki istisna var, ikisi de ayrıca onay ister: "Çöpü boşalt" bütün çöpü boşaltır, oradaki "Yalnızca buradan attıklarım" seçeneği ise geri alma listesindekileri siler. Önce her birinin hâlâ çöp klasöründeki aynı dosya olduğu doğrulanır (`erase.rs`).
3. Sistem klasörleri, anahtarlar (`.ssh` gibi), ana klasörler ve uygulama paketlerinin, sanal makinelerin ve iPhone yedeklerinin içi kapalıdır (`guard.rs`).
4. Taşımadan hemen önce her öğe yeniden denetlenir. Taramadan sonra değişen dosyaya dokunulmaz. Tarama 10 dakikadan eskiyse klasörler yeniden ölçülür, değişen onayda belirtilir.
5. Kopya temizliğinde en az bir kopya her zaman kalır. Benzer fotoğraflarda da öyle. Orada seçilip başka bir sayfadan silinseler de, öbür kopya seçili bir klasörün içinde olsa da böyledir. Hepsi ancak bütün kopyaların klasörleri seçilirse gider. Uygulama verileri, yazılım projeleri ve gizli klasörler kopya aramasına girmez, çünkü oradaki kopyalar gereklidir.
6. Telemetri yoktur. Tek ağ erişimi güncelleme denetimidir: uygulama en fazla günde bir kez GitHub’daki sürüm sayfasına son sürüm numarasını sorar. Kapatılabilir. Yeni sürüm yalnızca kullanıcı Güncelle’ye basınca iner ve yalnızca imzası `tauri.conf.json` içindeki açık anahtara uyuyorsa kurulur (`update.rs`).
7. "Dokunulmayacaklar" listesindeki yer, içindekiler ve onu çevreleyen klasörler silinemez.
8. İçinden bir program çalışan klasör taşınmaz (Mac).
9. Son elli temizlik geri alınabilir. Geri alma, çöptekinin aynı dosya olduğunu doğrular ve hiçbir şeyin üstüne yazmaz. Taşınan her öğe hemen not edilir (`undo.part`), bu yüzden yarıda kalan temizlik de geri alınabilir. Temizlik ya da taşıma sırasında uygulama kapatılırsa önce sorar, sonra sıradaki öğe bitince durur (`leave.rs`).
10. Uygulama kaldırılamazsa verilerine de dokunulmaz. Windows'ta programı yalnızca kendi kayıtlı kaldırıcısı kaldırır. Klasörü asla çöpe taşınmaz, `AppData` içinde bıraktıkları ancak kayıt defterindeki girdisi silindikten sonra ve işaretlenmemiş olarak sunulur (`programs.rs`). Bir mağazanın yönettiği oyunları yalnızca o mağaza kaldırır (`stores.rs`).
11. iCloud, Dropbox, OneDrive ve Google Drive içindeki öğeler onayda ayrıca belirtilir, çünkü diğer cihazlardan da silinirler.
12. "Dokunulmayacaklar" listesi okunamazsa yedekten geri gelir. O da olmazsa kullanıcı listeyi gözden geçirene kadar hiçbir şey silinmez.
13. Çalışan bir programın önbelleği silinmez. Son iki haftada değişmiş bir projenin derleme dosyaları asla güvenli diye sunulmaz. İçinde geri gelmeyen bir şey de olan önbellekler, örneğin JetBrains düzenleyicilerinin yerel geçmişi, hiçbir zaman güvenli diye önerilmez.
14. Başka diske taşırken önce kopyalanır, kopya o diskten geri okunup aslıyla karşılaştırılır. Aslı ancak ondan sonra çöpe gider. Öteki diskte hiçbir şeyin üstüne yazılmaz, yarıda kalan kopya aslına dokunmaz (`relocate.rs`). Uygulama verileri, gizli klasörler, ağ diskleri ve yalnızca bulutta duran dosyalar taşınmaz.
15. Öteki diskteki kopya doğrulanamıyorsa "Yalnızca buradan attıklarım" aslını silmez.
16. `sensitive.rs` içinde yeri yazılı tarayıcı profilleri, parola kasaları, kripto cüzdanları, fotoğraf arşivleri, mesajlar, postalar ve notlar silinebilir, ama onayda ayrıca belirtilir. `.kdbx` gibi parola kasaları ve `wallet.dat` dosyaları seçilen klasörün içindeyken de bulunur. Profilin içindeki önbellekler için uyarı çıkmaz.
17. Sunucuya gönderilmemiş değişiklik ya da commit içeren git projeleri onayda ayrıca belirtilir (`unsent.rs`). Kurulu olan git'e sorulur. Git bu sırada projenin ayarlarındaki komutları çalıştıramaz, ağa çıkamaz. Denetlenemeyen proje de belirtilir.

## Bu bilgisayarda saklananlar

Mac'te `~/Library/Application Support/app.gigabelly.desktop`, Windows'ta `%APPDATA%\app.gigabelly.desktop` içinde: `state.json` (ayarlar) ve yedeği `state.backup.json`, `history.json` (tartı), `scans/` (en fazla beş yerin son taraması, dosya adları dahil) ve listesi `scans.json`, `undo.json` (son elli temizlik), `log.txt` (açılışlar, hata kodları ve çökmeler, dosya adı içermez), `moves.json` (başka diske taşınanlar), `cleaned.json` (yeniden dolanları söylemek için temizlenen klasörler). Bozulan bir ayar dosyası `state.damaged.json` adıyla kenara konur. Klasör silinirse uygulama sıfırdan başlar.

## IT için

`belly` komutu macOS, Windows ve Linux'ta çalışır, yalnızca okur. Uygulamanın kendisi Linux'ta yok.

```sh
belly scan /srv --format json --private   # table, csv, html de olur
belly scan D:\ --gentle                   # iki iş parçacığıyla
belly scan /srv --skip /srv/backup        # bu klasörü atla
belly disks --fail-above 90               # herhangi bir disk %90'ı geçtiyse çıkış kodu 2
```

## Bilinen sınırlar

- Windows paketi imzasız. Bunun için Windows kod imzalama sertifikası gerekir.
- Mac'te tam sonuç için Tam Disk Erişimi izni gerekir. Uygulama eksik okunan klasör sayısını gösterir. İzin vermek istemeyen tek tek klasör seçebilir, diğerleri taramaya girmez.
- Önizleme yalnızca Mac'te var.
- Oyunlarını kendi yöneten mağazalardan Mac'te Steam ve Epic Games tanınır. Windows'ta başka mağazaların oyunları, mağaza onları sisteme kaydediyorsa listelenir. Epic Games yalnızca açılabilir, belli bir oyunu kaldırması istenemez.
- Windows'ta HEIC fotoğraflar açılamaz, bu yüzden benzer fotoğraf aramasına girmez. Kaç tane olduğu sayfada yazar.
- Windows'ta Geri Dönüşüm Kutusu'na girmeden silinenler (kutu kapalıysa ya da öğe çok büyükse) geri alınamaz. Microsoft Store uygulamaları listelenmez, kalıntılar da yalnızca GigaBelly açıkken kaldırılan programlar için bulunur.
- App Store'dan kurulan uygulamalar yönetici izni ister, onları Finder'dan silmek gerekir. Uygulamaların `Library/Preferences` içindeki küçük ayar dosyaları yerinde kalır.
- Windows'ta sabit bağlantılar (çoğu `C:\Windows\WinSxS` içinde) birden fazla sayılır, toplam gerçekten büyük görünebilir.
- APFS klonları taramada ayrı ayrı sayılır, kopya aramasında israf sayılmaz.
