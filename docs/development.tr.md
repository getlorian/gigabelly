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

`ui/src/brand.ts` içindeki `BRAND` satırını değiştir. Düğmeler, bağlantılar ve Belly'nin bütün tonları ondan türer. Uygulama simgesi ve HTML raporunun rengi için ardından `npm run icon` çalıştır.

Anlam taşıyan renkler `ui/src/app.css` içinde ve marka renginden bağımsızdır: kalıcı silme (`--danger`), temizlenebilir (`--pickle`), klasörler ve dosya türleri. Metinde ad `GigaBelly`, logoda `gigabelly` yazılır.

### Yazı tipleri

Üç ses var, hepsi `ui/src/app.css` başında:

- `--logo` (DynaPuff): yalnızca logo
- `--display` (Nunito): başlıklar, büyük sayılar (`.figure`), Belly'nin sözleri (`.voice`)
- `--ui` (Mac'te sistem yazısı, Windows'ta Geist): liste, menü, düğme, dosya adı ve yolu

Yazı boyutları da oradaki dokuz basamaklı ölçekten seçilir.

### Maskotu değiştirmek

`ui/src/mascot/` içine `MascotProps` alan bir bileşen yaz (`fullness`, `mood`, `pokes`), `index.ts` içindeki `MASCOTS` listesine bir satır ekle. Birden fazla maskot varsa ayarlarda seçim kendiliğinden görünür.

Belly'nin davranışları `ui/src/mascot/moves.ts` içindeki listelerde. Yeni bir tepki ya da sahne eklemek için listeye bir öğe eklemek yeter. Berenin fiziği `hat.ts`, tutup fırlatma `ui/src/lib/fling.ts`, silme düğmesine ve senin yokluğuna tepkisi `ui/src/lib/whims.svelte.ts` içinde. Kışın yağan karın tarihleri `ui/src/lib/season.svelte.ts` içindeki `FROM` ve `TO`, karın davranışı `snow.ts` içinde. Yılbaşı gösterisinin zamanlaması `ui/src/mascot/moves.ts` içindeki `SHOW`; denemek için `npm run ui` adresine `#now=2027-01-01T10:00:00` ekle.

### README görselleri

`docs/` içindeki resimler uygulamadaki Belly'den üretilir (`ui/src/art/Art.svelte`). Yenilemek için `npm run ui` açıkken `tools/record-art.sh` çalıştır. Yalnızca Mac'te.

### Şaka ve kural eklemek

- Metinler ve Belly'nin inkârları: `ui/src/lib/i18n.ts`
- Başarımlar: `ui/src/lib/achievements.ts`
- Temizlik kuralları: `crates/core/src/rules.rs`

## Güvenlik kuralları

1. Arayüz silinecek bir dosya yolu gönderemez. Yalnızca öğe numaralarını, hangi taramaya ait olduklarını ve onaylanan planın tek kullanımlık anahtarını gönderir. Tarama değiştiyse eski numaralar geçmez.
2. Kalıcı silme yoktur, her şey sistemin çöp kutusuna gider. İki istisna var, ikisi de ayrıca onay ister: "Sifonu çek" bütün çöpü boşaltır, oradaki "Yalnızca buradan attıklarım" seçeneği ise geri alma listesindekileri siler. Önce her birinin hâlâ çöp klasöründeki aynı dosya olduğu doğrulanır (`erase.rs`).
3. Sistem klasörleri, anahtarlar (`.ssh` gibi), ana klasörler ve uygulama paketlerinin içi kapalıdır (`guard.rs`).
4. Taşımadan hemen önce her öğe yeniden denetlenir. Taramadan sonra değişen dosyaya dokunulmaz. Tarama 10 dakikadan eskiyse klasörler yeniden ölçülür, değişen onayda belirtilir.
5. Kopya temizliğinde en az bir kopya her zaman kalır. Benzer fotoğraflarda da öyle.
6. Telemetri yoktur. Tek ağ erişimi güncelleme denetimidir: uygulama en fazla günde bir kez GitHub’daki sürüm sayfasına son sürüm numarasını sorar. Bir şey indirmez, kurmaz ve kapatılabilir.
7. "Dokunulmayacaklar" listesindeki yer, içindekiler ve onu çevreleyen klasörler silinemez.
8. İçinden bir program çalışan klasör taşınmaz (Mac).
9. Son elli temizlik geri alınabilir. Geri alma, çöptekinin aynı dosya olduğunu doğrular ve hiçbir şeyin üstüne yazmaz.
10. Uygulama kaldırılamazsa verilerine de dokunulmaz. Windows'ta programı yalnızca kendi kayıtlı kaldırıcısı kaldırır. Klasörü asla çöpe taşınmaz, `AppData` içinde bıraktıkları ancak kayıt defterindeki girdisi silindikten sonra ve işaretlenmemiş olarak sunulur (`programs.rs`).
11. iCloud, Dropbox, OneDrive ve Google Drive içindeki öğeler onayda ayrıca belirtilir, çünkü diğer cihazlardan da silinirler.
12. "Dokunulmayacaklar" listesi okunamazsa yedekten geri gelir. O da olmazsa kullanıcı listeyi gözden geçirene kadar hiçbir şey silinmez.
13. Çalışan bir programın önbelleği silinmez. Son iki haftada değişmiş bir projenin derleme dosyaları asla güvenli diye sunulmaz.
14. Başka diske taşırken önce kopyalanır, kopya o diskten geri okunup aslıyla karşılaştırılır. Aslı ancak ondan sonra çöpe gider. Öteki diskte hiçbir şeyin üstüne yazılmaz, yarıda kalan kopya aslına dokunmaz (`relocate.rs`). Uygulama verileri, gizli klasörler, ağ diskleri ve yalnızca bulutta duran dosyalar taşınmaz.
15. Öteki diskteki kopya doğrulanamıyorsa "Yalnızca buradan attıklarım" aslını silmez.

## Bu bilgisayarda saklananlar

Mac'te `~/Library/Application Support/app.gigabelly.desktop`, Windows'ta `%APPDATA%\app.gigabelly.desktop` içinde: `state.json` (ayarlar) ve yedeği `state.backup.json`, `history.json` (tartı), `scans/` (en fazla beş yerin son taraması, dosya adları dahil) ve listesi `scans.json`, `undo.json` (son elli temizlik), `moves.json` (başka diske taşınanlar). Bozulan bir ayar dosyası `state.damaged.json` adıyla kenara konur. Klasör silinirse uygulama sıfırdan başlar.

## IT için

```sh
belly scan /srv --format json --private   # table, csv, html de olur
belly scan D:\ --gentle                   # iki iş parçacığıyla
belly scan /srv --skip /srv/backup        # bu klasörü atla
belly disks --fail-above 90               # herhangi bir disk %90'ı geçtiyse çıkış kodu 2
```

## Bilinen sınırlar

- Paketler imzasız. Dağıtım için Apple Developer ve Windows kod imzalama sertifikası gerekir.
- Mac'te tam sonuç için Tam Disk Erişimi izni gerekir. Uygulama eksik okunan klasör sayısını gösterir. İzin vermek istemeyen tek tek klasör seçebilir, diğerleri taramaya girmez.
- Önizleme yalnızca Mac'te var.
- Windows'ta HEIC fotoğraflar açılamaz, bu yüzden benzer fotoğraf aramasına girmez. Kaç tane olduğu sayfada yazar.
- Windows'ta Geri Dönüşüm Kutusu'na girmeden silinenler (kutu kapalıysa ya da öğe çok büyükse) geri alınamaz. Microsoft Store uygulamaları listelenmez, kalıntılar da yalnızca GigaBelly açıkken kaldırılan programlar için bulunur.
- App Store'dan kurulan uygulamalar yönetici izni ister, onları Finder'dan silmek gerekir. Uygulamaların `Library/Preferences` içindeki küçük ayar dosyaları yerinde kalır.
- Windows'ta sabit bağlantılar (çoğu `C:\Windows\WinSxS` içinde) birden fazla sayılır, toplam gerçekten büyük görünebilir.
- APFS klonları taramada ayrı ayrı sayılır, kopya aramasında israf sayılmaz.
