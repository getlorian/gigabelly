<div align="center">

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/hero-still.webp">
  <img src="docs/hero.webp" width="880" alt="Siyah bereli, turuncu kilden Belly, ucu ısırılmış bir depolama çubuğunun yanında duruyor ve başka yere bakıyor.">
</picture>

<h3>Senin diskin. Onun öğle yemeği.</h3>

Diskin dolmuş, kimse nedenini bilmiyor. Belly biliyor ama söylemiyor.<br>GigaBelly, Mac'inde ya da PC'nde yeri neyin kapladığını gösterir ve geri almana yardım eder.

**Ücretsiz** · **Hesap yok** · **Takip yok** · **Türkçe ve İngilizce**

[English](README.md)

</div>

<br>

## Üç adım

<table>
  <tr>
    <td width="33%"><img src="docs/find.webp" alt="Belly küçük bir küpü yutuyor"></td>
    <td width="33%"><img src="docs/choose.webp" alt="Belly başındaki ağır küpün altında ezilmiş"></td>
    <td width="33%"><img src="docs/undo.webp" alt="Küpler Belly'ye geri uçuyor"></td>
  </tr>
  <tr>
    <td valign="top"><b>1. Bul</b><br>Diskini tara. Büyükleri, eskileri ve iki kez duranları gör.</td>
    <td valign="top"><b>2. Sen seç</b><br>Neyin gideceğine sen karar ver. Onaylamadan hiçbir şey yerinden oynamaz.</td>
    <td valign="top"><b>3. Vaz mı geçtin?</b><br>Her şey çöpte bekler. GigaBelly yerine geri koyabilir.</td>
  </tr>
</table>

## İçeriden bir bakış

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/map-dark-tr.webp"><img src="docs/map-tr.webp" alt="Harita: klasörler daire olarak görünüyor, en büyüğü turuncu, yanında boyut listesi var"></picture>

<table>
  <tr>
    <td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/diet-dark-tr.webp"><img src="docs/diet-tr.webp" alt="Gereksiz dosyalar: kendini yenileyen önbellekler ve günlükler, önce bakılacak eski kurulum dosyaları ve iPhone yedekleri"></picture></td>
    <td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/confirm-dark-tr.webp"><img src="docs/confirm-tr.webp" alt="Onay penceresi toplam 130 GB'lık üç dosyayı sıralıyor ve çöpe taşınsın mı diye soruyor"></picture></td>
  </tr>
  <tr>
    <td valign="top">Güvenle silinebilecekler, yalnızca senin karar verebileceklerinden ayrı durur.</td>
    <td valign="top">Gitmeden önce her dosyayı görürsün.</td>
  </tr>
</table>

<table>
  <tr>
    <td width="50%"><img src="docs/check-tr.webp" alt="Açık temada disk özeti: yerin yeterli olduğu yazıyor, yeşil kutu 120 GB yer açmayı öneriyor, çöpte 18,4 GB bekliyor"></td>
    <td width="50%"><img src="docs/check-dark-tr.webp" alt="Aynı özet koyu temada"></td>
  </tr>
  <tr>
    <td valign="top"><b>Açık</b></td>
    <td valign="top"><b>Koyu</b></td>
  </tr>
</table>

Sistemine uyar. İstersen ayarlardan birini seçersin.

## Menüde ne var

| Bölüm | Ne işe yarar |
|---|---|
| **Temizle** | Hemen gidebilecekler: önbellekler, günlükler ve eski kurulum dosyaları. Kod yazıyorsan `node_modules`, derleme çıktıları ve paket önbellekleri de. Unutulanlar sekmesi aylardır duran indirilenleri ve ekran görüntülerini listeler. Sağlık sekmesi diskinin ve bataryanın durumunu, yedeğin olup olmadığını söyler |
| **Dosyalar** | Yerin nereye gittiğini gösteren harita, en büyük dosyaların, yıllardır değiştirmediğin büyük dosyalar, kopyalar ve birbirine benzeyen fotoğraflar |
| **Uygulamalar** | Uygulamayı, geride bıraktıklarıyla birlikte kaldırır. Bilgisayarla birlikte kendiliğinden başlayanları gösterir |
| **Çöp sepeti** | Attıklarını geri koyar ya da boşaltıp yeri açar |
| **Ayarlar** | Geçen seferden beri ne büyümüş, rapor ve başarımlar da burada |

Hemen 20 GB mı lazım? Söyle, Belly listeyi hazırlasın. Silmeye kıyamadığını da başka bir diske taşır.

Şaka istemiyorsan Belly'nin yorumlarını ayarlardan kapatabilirsin. Anlayışla karşılamaya çalışır.

## Dosyaların güvende

Her şeyi yer ama terbiyelidir.

- Sildiklerin çöpe gider. Ancak sen çöpü boşaltıp onaylayınca kalıcı olarak silinir.
- Sistem dosyalarına ve anahtarlarına dokunmaz. "Dokunulmayacaklar" listene eklediklerine de.
- Kopyaları temizlerken bir tanesi hep kalır.
- Klasörde tarayıcı profili, parola yöneticisi, kripto cüzdanı ya da henüz push'lamadığın bir git projesi varsa onaydan önce söyler.
- iCloud, Dropbox, OneDrive ya da Google Drive'dan sildiğin şey öbür cihazlarından da silinir. Bunu da hatırlatır.
- Dosyalarınla ilgili hiçbir şey bilgisayarından çıkmaz. Uygulama yalnızca kendi güncellemesi için internete bağlanır: günde bir kez GitHub'a son sürümü sorar (kapatabilirsin), Güncelle'ye basınca indirir.

## GigaBelly'yi edin

[Releases](https://github.com/getlorian/gigabelly/releases/latest) sayfasından indir:

- **Mac** (macOS 12 ve sonrası, Apple Silicon ve Intel): `.dmg` dosyası. GigaBelly'yi Uygulamalar klasörüne sürükle. Ya da [Homebrew](https://brew.sh) ile: `brew install --cask getlorian/tap/gigabelly`
- **Windows** (beta): `.exe` dosyası. Çalıştır, kurulur. Ya da winget ile: `winget install Lorian.GigaBelly`

Mac uygulaması imzalı ve Apple'ın denetiminden geçti. Windows paketi henüz imzalı değil, bu yüzden Windows ilk açılışta uyarır: **Ek bilgi > Yine de çalıştır**'ı seç.

GigaBelly daha genç. Apple Silicon Mac'lerde geliştiriliyor, Windows PC'de de test edildi.

### Terminal için

`belly`, aynı taramanın komut hali. Betikler ve sunucular için. Yalnızca bakar, hiçbir şey silemez. [Releases](https://github.com/getlorian/gigabelly/releases/latest) sayfasındaki `belly_…` dosyaları macOS, Windows ve Linux için.

```sh
belly scan ~/Downloads        # orada ne büyük
belly disks --fail-above 90   # bir disk %90'ı geçtiyse çıkış kodu 2
```

[Diğer seçenekler](docs/development.tr.md#it-için) ya da [kendin derle](docs/development.tr.md#çalıştırma).

## Bize yaz

Bir sorun mu buldun, bir fikrin mi var? [Issue aç](https://github.com/getlorian/gigabelly/issues). Katkı vermek istersen [CONTRIBUTING.md](CONTRIBUTING.md) ve [geliştirici notları](docs/development.tr.md) ile başla.

<br>

<div align="center">
<sub><a href="https://github.com/getlorian">Lorian</a> yapımı · <a href="LICENSE">GPL-3.0</a> · <a href="THIRD_PARTY_LICENSES.txt">Üçüncü taraf lisansları</a> · <a href="SECURITY.md">Güvenlik</a><br>
Kullanabilir, değiştirebilir ve paylaşabilirsin. Değiştirip paylaşırsan kaynağını da paylaş, kendi adını ve maskotunu ver.</sub>
</div>
