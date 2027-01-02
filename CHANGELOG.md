# Sürüm notları

En yeni sürüm en üstte. Her sürümde ne eklendiği, ne düzeldiği ve neyin henüz denenmediği yazar. [English](CHANGELOG.en.md)

## 0.15.0 (2 Ocak 2027)

Paketler: `GigaBelly_0.15.0_universal.dmg` ve `belly_0.15.0_macos.zip` (Apple Silicon ve Intel), ikisi de imzalı ve Apple onaylı. Windows için `GigaBelly_0.15.0_x64-setup.exe` ve `belly_0.15.0_windows.zip`, imzasız. Linux için `belly_0.15.0_linux_x86_64.tar.gz` ve `belly_0.15.0_linux_aarch64.tar.gz`, yalnızca `belly` komutu

**Eklendi**
- Temizle bölümünde "Sağlık" sekmesi: diskin sorun bildiriyor mu, ne kadar yıpranmış, kaç saat çalışmış, batarya ilk günkü gücünün ne kadarını koruyor ve Time Machine ya da Dosya Geçmişi açık mı. Yalnızca sistemin yönetici izni istemeden söylediklerini okur, gerisine "bilinmiyor" der
- Disk arıza sinyali verirse ana sayfada uyarı çıkıyor. "Diske göz kulak ol" açıksa pencere kapalıyken de bir kez haber veriyor, son yedek 30 günden eskiyse de
- Ana sayfa diskin neden dolduğunu söylüyor: yaklaşık bir hafta önceki taramadan beri ne kadar dolduğu ve en çok neyin büyüdüğü. Ada tıklayınca haritada açılıyor
- Temizle bölümünde "Unutulanlar" sekmesi: 3 ay, 6 ay ya da 1 yıldır İndirilenler klasöründe duran dosya ve klasörler ile masaüstünde ve Resimler'de kalmış ekran görüntüleri. Yeni inen ama tarihi eski görünen dosyalar listeye girmiyor, hiçbir şey kendiliğinden seçilmiyor. Alt klasörlere koyduğun ekran görüntülerine bakmıyor
- Uygulamalar bölümünde "Açılışta başlayanlar" sekmesi: bilgisayarla birlikte kendiliğinden başlayan uygulamalar ve arka plan parçaları, kapatmak için ayarlara giden bir düğmeyle. GigaBelly kendisi bir şey kapatmıyor. macOS yönetici izni olmadan hepsini söylemediği için liste eksik olabilir
- Başarımlar sayfasında "Özet kartı": ne kadar temizlediğini gösteren, paylaşılabilir bir resim. Dosya adı içermiyor. Yıllara göre sayım bu sürümle başlıyor, daha eskisi toplamda görünüyor
- Mac'te masaüstü ve bildirim merkezi için widget: diskte ne kadar boş yer kaldığını gösteriyor, Belly disk doldukça şişiyor. Küçük ve orta boyu var, orta boy diskin durumunu da söylüyor. macOS'in dilini kullanıyor ve kendiliğinden yenileniyor, ama bir temizlikten sonra yeni sayının görünmesi biraz sürebilir
- Gereksiz dosyalar, Flutter ve Dart'ın indirdiği paketleri ve Android emülatörlerinin sistem dosyalarını da buluyor. Emülatör sistemleri "Önce bir bak" altında, çünkü onları kullanan emülatör yeniden indirilene kadar açılmaz

**Değişti**
- Menüde 13 sayfa yerine 5 bölüm var: Temizle, Dosyalar, Uygulamalar, Çöp sepeti ve Ayarlar. Öteki sayfalar bu bölümlerin içinde sekme oldu, hiçbiri kaldırılmadı
- Sayfaların ve düğmelerin tek ve düz bir adı var: "Tükürt şunu" yerine "Çöpe taşı", "Sifonu çek" yerine "Çöpü boşalt", "Kendini yeniler" yerine "Güvenle silinebilir". "Özellik isimleri" ayarı bu yüzden kalktı
- Yazılımcı artıkları "Gereksiz dosyalar" sayfasında ayrı bir bölüm. Böyle dosyalar yoksa görünmüyor. Ana sayfadaki listeden silinenler de artık yazılımcı başarımlarına sayılıyor
- Ana sayfada yalnızca toplam, temizlenebilecek alan ve çöp görünüyor. Dosya türleri ve en büyük dosyalar "Ayrıntılar"ın altında. İlk açılışta tek bir düğme var, öteki seçenekler "Başka bir yeri tara"nın altında
- Temizlik bitince çöp oradan boşaltılabiliyor. Kalıcı silmeden önce yine soruyor ve çöpte başka şeyler de varsa yalnızca buradan atılanlar seçili geliyor
- Ana sayfa önce diskin durumunu söylüyor ("Yerin yeterli", "Diskin dolmak üzere") ve ne yapman gerektiğini açıklıyor. Sayılar altında
- "Yer aç" penceresi dosya türlerini tek tek saymak yerine iki satırda özetliyor. Tam liste "Ayrıntılar"ın altında
- Temizlikten ve çöpü boşalttıktan sonra açılan yerin yaklaşık kaç fotoğraf, şarkı ya da saatlik video ettiği yazıyor
- Mac'te Tam Disk Erişimi'nin nasıl verileceği resimle anlatılıyor
- Windows'un geçici klasöründe içinde belge ya da fotoğraf olan dosya ve klasörler artık önerilmiyor. E-postadan açılıp orada değiştirilmiş bir belge olabilir
- "Eğlence zabıtası" başarımı için Belly'nin yorumlarını kapatmak yetiyor

**Düzeltildi**
- Windows'ta `winget uninstall --silent` sessizce kaldırmak yerine kaldırma penceresini açıyordu
- Harici diskteki bir temizlik, disk çıkarılıp takıldıktan sonra geri alınamayabiliyordu. Disk takılı değilken geri alma kaydı da siliniyordu. Artık kayıt diski bekliyor. Önceki sürümlerin kayıtlarında disk kimliği olmadığı için onlar yine geri alınamayabilir
- Gönderilmemiş git işi uyarısı dalsız (detached HEAD) commit'leri, worktree'leri ve submodule'leri atlıyordu
- Kopya ya da benzer fotoğraf ararken başlatılan temizlik, arama bitene kadar bekliyordu. Artık aramayı durduruyor
- Durdurulan bir aramadan sonra ekranda kalan kopya gruplarında son kopya korunmuyordu
- exFAT ve FAT disklerde çöp sayılamıyor, hep başka dosyalar da varmış gibi görünüyordu
- Windows'un uygulama listesinde yayıncı `gigabelly` görünüyordu, artık Lorian yazıyor

**Henüz denenmedi**
- Widget masaüstünde denendi, ama macOS 27'den eski sürümlerde ve imzalı paketle denenmedi

## 0.14.1 (28 Aralık 2026)

Paketler: `GigaBelly_0.14.1_universal.dmg` ve `belly_0.14.1_macos.zip` (Apple Silicon ve Intel), ikisi de imzalı ve Apple onaylı. Windows için `GigaBelly_0.14.1_x64-setup.exe` ve `belly_0.14.1_windows.zip`, imzasız. Linux için `belly_0.14.1_linux_x86_64.tar.gz` ve `belly_0.14.1_linux_aarch64.tar.gz`, yalnızca `belly` komutu

**Eklendi**
- Uygulamayı ilk açışta bir karşılama sayfası. Belly yukarıdan düşüyor, bir yığın dosyayı yiyip geri tükürüyor, sen de tema ve dil seçiyorsun. "Hareketi azalt" açıksa yalnızca duruyor

**Düzeltildi**
- Güncelleme düğmesi 0.13.4 yazıp 0.14.0 kurabiliyordu, çünkü günlük denetimde bulduğu sürümü gösteriyordu. Artık numarayı indirme başlayınca yazıyor

**Henüz denenmedi**
- Yeni güncelleme düğmesi gerçek bir güncellemeyle
- Karşılama sayfası Windows'ta

## 0.14.0 (28 Aralık 2026)

Paketler: `GigaBelly_0.14.0_universal.dmg` ve `belly_0.14.0_macos.zip` (Apple Silicon ve Intel), ikisi de imzalı ve Apple onaylı. Windows için `GigaBelly_0.14.0_x64-setup.exe` ve `belly_0.14.0_windows.zip`, imzasız. Linux için `belly_0.14.0_linux_x86_64.tar.gz` ve `belly_0.14.0_linux_aarch64.tar.gz`, yalnızca `belly` komutu

**Eklendi**
- Silinecek klasörde sunucuya gönderilmemiş değişiklik ya da commit içeren bir git projesi varsa onay penceresi uyarıyor ve projenin adını yazıyor
- Onay penceresi fotoğraf arşivi, Mesajlar, Mail, Signal, WhatsApp, Outlook, Thunderbird, Notlar, Anımsatıcılar, Kişiler ve Takvim verileri için de uyarıyor
- Temizlik ya da başka diske taşıma sürerken uygulama kapatılırsa önce soruyor. "Durdur ve çık" denirse sıradaki öğeyi bitirip kapanıyor
- Dev Calories, Swift'in `.build`, Flutter'ın `build` ve CMake'in derleme klasörlerini buluyor
- Uygulama açılışları, hata kodlarını ve çökmeleri bilgisayardaki küçük bir günlüğe yazıyor. Günlükte dosya adı yok, hiçbir yere gönderilmiyor. "Sorun bildir" son satırlarını kopyalıyor
- Sürüm notlarının İngilizcesi var: `CHANGELOG.en.md`

**Değişti**
- Clone Army uygulama verilerine, yazılım projelerine, gizli klasörlere ve iPhone yedeklerine bakmıyor. Oradaki kopyalar gerekli, "Fazla kopyaları seç" onları da seçiyordu. iCloud Drive ve öbür bulut klasörleri aranmaya devam ediyor
- Playwright, Puppeteer ve Cypress'in indirdiği tarayıcılar artık "Önce bir bak" altında. Kendiliğinden geri gelmiyorlar
- Parallels, VMware ve UTM sanal makinelerinin, Lightroom arşivlerinin ve iPhone yedeklerinin içinden tek tek dosya silinemiyor, yalnızca bütünü silinebiliyor
- Çöp boşaltılırken yeni temizlik ya da geri alma başlatılamıyor. O sırada çöpe giden bir şey de silinebilirdi

**Düzeltildi**
- Clone Army'de bir kopya, haritada da öbür kopyanın bulunduğu klasör seçilince ikisi birden çöpe gidebiliyordu
- Kopya ya da benzer fotoğraf aranırken pencere gizlenip açılınca uygulama arama bitene kadar donuyordu
- Temizlik yarıda kesilirse o ana kadar taşınanlar geri alma listesine girmiyordu
- Başka diske taşıma yarıda kesilirse öbür diskte yarım bir kopya kalıyordu. Artık sonraki açılışta siliniyor

**Henüz denenmedi**
- Kapatma, yarıda kesilme ve geri alma Mac'te gerçek uygulamayla, uydurma dosyalarla denendi. Git dışındaki uyarılar gerçek verilerle denenmedi
- Çöp boşaltılırken temizliğin engellenmesi elle denenmedi
- Windows'ta yalnızca otomatik testler çalıştırıldı, elle denenmedi. Windows'ta uygulama içinden güncelleme de henüz denenmedi

## 0.13.4 (27 Aralık 2026)

Paketler: `GigaBelly_0.13.4_universal.dmg` ve `belly_0.13.4_macos.zip` (Apple Silicon ve Intel), ikisi de imzalı ve Apple onaylı. Windows için `GigaBelly_0.13.4_x64-setup.exe` ve `belly_0.13.4_windows.zip`, imzasız. Linux için `belly_0.13.4_linux_x86_64.tar.gz` ve `belly_0.13.4_linux_aarch64.tar.gz`, yalnızca `belly` komutu. 0.13.3 yayımlanmadı

**Değişti**
- Windows'ta saatin yanındaki simge artık turuncu Belly. Önceden tek renk siyah ya da beyazdı

**Düzeltildi**
- Windows'ta o simgeden açılan küçük pencere gri görünüyordu. Rengi arkadaki masaüstünden geliyordu, saydamlık kapalıyken de düz griydi. Artık camın rengini uygulama kendisi çiziyor

**Henüz denenmedi**
- Yeni simge ve küçük pencere Windows'ta elle denendi. Windows'ta uygulama içinden güncelleme henüz denenmedi

## 0.13.2 (26 Aralık 2026)

Paketler: `GigaBelly_0.13.2_universal.dmg` ve `belly_0.13.2_macos.zip` (Apple Silicon ve Intel), ikisi de imzalı ve Apple onaylı. Windows için `GigaBelly_0.13.2_x64-setup.exe` ve `belly_0.13.2_windows.zip`, imzasız. Linux için `belly_0.13.2_linux_x86_64.tar.gz` ve `belly_0.13.2_linux_aarch64.tar.gz`, yalnızca `belly` komutu

**Eklendi**
- Seçilen klasörün içinde parola kasası (`.kdbx`, `.opvault`, `.agilekeychain`) ya da `wallet.dat` varsa onay penceresi uyarıyor ve dosyanın adını yazıyor. Önceden yalnızca dosyanın kendisi seçilince uyarıyordu
- Dev Calories, Cargo'nun git önbelleğini, indirilen Gradle sürümlerini, Conda ortamlarını ve paketlerini, Rust araç zincirlerini buluyor. Conda paketleri ve Rust araç zincirleri yalnızca bilgi olarak gösteriliyor, kendi araçlarıyla silinmeleri gerekiyor
- Çöpe taşıma sırasında Belly öğeleri çöp kutusuna taşıyor. Altında taşınan boyut, kaçıncı öğede olduğu ve öğenin adı yazıyor
- Taşınamayan öğeler bitiş ekranında boyutu ve sebebiyle görünüyor, oradan yeniden denenebiliyor. Temizlik listesinde de ayrı bir bölümde duruyor
- The Toilet, boşaltma sürerken kalan boyutu ve geçen süreyi, bitince ne kadar silindiğini ve çöpte ne kaldığını yazıyor
- `belly` komutu Windows ve Linux için de paketleniyor
- Mac uygulaması Homebrew ile de kurulabiliyor

**Değişti**
- Conda kurulumlarının içindeki `__pycache__` klasörleri artık derleme çıktısı olarak önerilmiyor

**Düzeltildi**
- Yeşil kutu, o an taşınamayacak öğeleri de toplama katıyordu: çalışan bir programın klasörü, az önce taşınamayanlar ve taramadan sonra başka yerden silinenler. Bu yüzden temizlikten sonra aynı boyutu yeniden öneriyordu
- Mac'te çöpü boşaltmak iki dakikadan uzun sürünce, Finder silmeye devam ettiği hâlde hata çıkıyordu

**Henüz denenmedi**
- Taşıma ve boşaltma ekranları önizlemede uydurma verilerle denendi. Gerçek ve büyük bir çöple, iki dakikadan uzun süren bir boşaltmayla denenmedi
- Yeni kurallar uydurma klasörlerle denendi, gerçek bir Conda kurulumuyla denenmedi

## 0.13.1 (25 Aralık 2026)

Paketler: `GigaBelly_0.13.1_universal.dmg` ve `belly_0.13.1_macos.zip` (Apple Silicon ve Intel), ikisi de imzalı ve Apple onaylı. Windows için `GigaBelly_0.13.1_x64-setup.exe`, imzasız

**Eklendi**
- Tarayıcı profili, parola yöneticisi ya da kripto cüzdanı çöpe atılmak üzereyse onay penceresi ayrıca uyarıyor: çöp boşaltılınca geri dönüşü yok. Profilin içindeki önbellekler için uyarı çıkmıyor
- README'de uygulamanın ekran görüntüleri var

**Değişti**
- Yılbaşı gösterisi, uygulamayı yeni kuran birinin ilk taramasının önüne geçmiyor. Tarama yaptıktan sonraki ilk açılışta oynuyor. Gösteri her yıl çalışıyor ve o yılı yazıyor

**Düzeltildi**
- Onay penceresi ekrandan uzun olunca alttaki düğmelere ulaşılamıyordu. Artık kayıyor

**Henüz denenmedi**
- Hassas veri uyarısı önizlemede uydurma verilerle, yer tanıma otomatik testle denendi. Gerçek bir tarayıcı profiliyle denenmedi
- Bir başka klasörün içinde kalan parola kasası dosyaları (`.kdbx`) aranmıyor, yalnızca dosyanın kendisi seçilince uyarı çıkıyor

## 0.13.0 (25 Aralık 2026)

Paketler: `GigaBelly_0.13.0_universal.dmg` ve `belly_0.13.0_macos.zip` (Apple Silicon ve Intel), ikisi de imzalı ve Apple onaylı. Windows için `GigaBelly_0.13.0_x64-setup.exe`, imzasız

**Eklendi**
- App Buffet, bir mağazanın kurduğu oyunları gerçek boyutuyla gösteriyor ve kaldırmayı o mağazaya açtırıyor. Mac'te Steam ve Epic Games, Windows'ta Epic Games. Windows'taki Steam oyunları zaten listedeydi. Önce soruyor, dosyaların çöpe gitmeyeceğini söylüyor, oyun gidince kalan kısayolu gösteriyor
- Belly Diet, Dev Calories ve temizlik listesinde, daha önce temizlenen bir yer yeniden dolduysa son temizlik tarihi ve ne kadarının geri geldiği yazıyor
- Finder'da ve Windows Gezgini'nde bir klasöre ya da diske sağ tıklayınca "GigaBelly ile tara"
- Menü çubuğundaki (Windows'ta saatin yanındaki) simgeye tıklayınca küçük bir cam pencere açılıyor (macOS 26'da Liquid Glass, Windows'ta Acrylic): boş yer, hemen açılabilecek miktar, en çok büyüyen üç yer ve kısa yollar. "Tara" büyük pencereyi açmadan, orada tarıyor. Menü sağ tıkta. Pencere beş dakika kullanılmazsa bellekten atılıyor
- Bildirime tıklayınca ilgili sayfa açılıyor. Disk dolduğunda bildirim, ne kadarının hemen açılabileceğini de söylüyor
- Çöpte bekleyen miktar ana sayfada, simge penceresinde ve disk doldu bildiriminde yazıyor. Temizlik listesi artık yalnızca GigaBelly'nin attıklarını değil, çöpün tamamını sayıyor
- **Güncelle düğmesi.** Yeni sürüm artık tek tıkla iniyor, imzası denetleniyor, kuruluyor ve uygulama yeniden açılıyor. Süren bir tarama, temizlik ya da taşıma varsa bitmesini bekliyor. Kurulamazsa eski sürüm yerinde kalıyor ve indirme sayfası öneriliyor
- **Aradaki fark ne?** Ana sayfada, taramadaki toplam ile diskin dolu görünen kısmı tutmuyorsa nedenini satır satır gösteriyor: iki kez sayılan kopyalar, taramanın göremediği ya da dışında kalan yer, sistemin gerekince boşaltacağı yer
- Seçili dosyaların listesi alttaki çubuktan açılıyor, tek tek çıkarılabiliyor

**Değişti**
- Seçim sayfa ya da klasör değiştirince silinmiyor. Farklı sayfalardan toplanıp tek seferde çöpe atılabiliyor. Kopyalardan biri yine her zaman kalıyor
- Disk doldu bildirimi, durum kötüleşirse yeniden geliyor: %95'te ve 5 GB'tan az yer kalınca
- Menü çubuğundaki simge tek renk bir Belly oldu, sistemin öbür simgeleriyle uyumlu. Windows'ta görev çubuğunun rengine göre siyah ya da beyaz
- Bildirimler sistemin güncel bildirim altyapısını kullanıyor. Mac, "Diske göz kulak ol" açıksa bir kez izin soruyor

**Düzeltildi**
- JetBrains ve Android Studio önbellekleri "Kendini yeniler" altında ve işaretli geliyordu. İçlerinde geri gelmeyen yerel geçmiş olduğu için artık "Önce bir bak" altında. Poetry'nin Python ortamları da öyle
- Çöpteki dosyalar Big Boys'ta, aramada ve önerilerde yeniden çıkıyordu. Temizlikten sonra "en çok büyüyen" olarak çöp görünüyordu
- Yeni inen ama eski tarihli dosyalar Fossil Museum'da ve eski dosya önerilerinde çıkıyordu. Son 90 günde gelenler artık listelenmiyor
- Windows'ta App Buffet'te bazı programların (Blender gibi) ikonu çıkmıyordu. Programın kaydında ikon yoksa artık Windows Installer kaydına, Başlat menüsü kısayoluna ve programın klasörüne de bakılıyor
- Mac'te Steam oyunları Steam ikonuyla görünüyordu. Artık oyunun kendi ikonu, o yoksa Steam'deki kapağı görünüyor

**Henüz denenmedi**
- 0.12.9 ve öncesinde Güncelle düğmesi yok, bu sürüme elle geçmek gerekiyor
- Güncelleme, gerçek bir GitHub sürümüyle ve Windows'ta denenmedi
- Yeni seçim çubuğu ve çöp satırı yalnızca tarayıcıda, uydurma verilerle denendi
- Steam'den gerçek bir oyun kaldırılarak denenmedi
- Epic Games gerçek bir kurulumla denenmedi
- Bildirimler ve tıklanınca açılan sayfa imzalı pakette denenmedi
- Windows'taki ikonlar, sağ tık menüsü, simge penceresi ve bildirimler gerçek bir bilgisayarda denenmedi

## 0.12.9 (25 Aralık 2026)

Paketler: `GigaBelly_0.12.9_universal.dmg` ve `belly_0.12.9_macos.zip` (Apple Silicon ve Intel), ikisi de imzalı ve Apple onaylı

**Eklendi**
- **Bu ne?** Haritada, Big Boys'ta ve diğer listelerde bir dosyanın ya da klasörün ne olduğunu ve silinirse ne olacağını söylüyor. Sağ tık menüsünde ve açılan satırda. Tanımadığını uydurmuyor, içinde durduğu klasörü anlatıyor
- Haritada açık olan klasör tanınıyorsa ne olduğu boyutunun altında yazıyor
- **Sorun bildir.** Ayarlar'da ve beklenmeyen hatalarda. Sürümü, sistemi ve son hata kodunu kopyalayıp GitHub'ı açıyor. Dosya adları kopyalanmıyor
- `belly` komutu Mac için ayrı indiriliyor

**Henüz denenmedi**
- Sorun bildirme sayfası, depo herkese açılana kadar başkalarında açılmaz
- Çöpü boşaltma, yeni imza ayarlarıyla elle denenmedi
- Windows uygulaması gerçek bir bilgisayarda, Mac uygulaması Intel işlemcide elle denenmedi

## 0.12.8 (24 Aralık 2026)

Paket: `GigaBelly_0.12.8_universal.dmg` (Apple Silicon ve Intel), Developer ID ile imzalı ve Apple onaylı (notarized)

**Eklendi**
- Belly Diet, Dev Calories ve temizlik listesinde her satır ne olduğunu ve silinirse ne olacağını yazıyor. Belly'nin yorumları açıklamanın altında
- Önbellek ve günlük klasörlerinde, tanınıyorsa klasör adı yerine uygulamanın adı görünüyor

**Değişti**
- Mac paketi sertifikayla imzalı ve Apple onaylı. İlk açılıştaki "Yine de Aç" adımı kalktı. Korumalı çalışma ayarı (hardened runtime) açık

**Henüz denenmedi**
- Çöpü boşaltma, yeni imza ayarlarıyla elle denenmedi
- Windows uygulaması gerçek bir bilgisayarda, Mac uygulaması Intel işlemcide elle denenmedi

## 0.12.7 (24 Aralık 2026)

Paket: `GigaBelly_0.12.7_universal.dmg` (Apple Silicon ve Intel), sertifikasız. Windows paketi henüz derlenmedi

**Eklendi**
- Kullanılan yazı tiplerinin ve kütüphanelerin lisans metinleri `THIRD_PARTY_LICENSES.txt` dosyasında toplandı. GPL-3.0 metniyle birlikte paketin içinde geliyor

**Değişti**
- Windows sürümü README'de beta olarak işaretlendi

**Henüz denenmedi**
- Windows uygulaması gerçek bir bilgisayarda, Mac uygulaması Intel işlemcide elle denenmedi

## 0.12.6 (24 Aralık 2026)

Paketler: `GigaBelly_0.12.6_universal.dmg` (Apple Silicon ve Intel) ve `GigaBelly_0.12.6_x64-setup.exe` (Windows). İkisi de sertifikasız

**Değişti**
- Weight History yenilendi: üstte güncel boyut ve ilk taramadan beri değişim, altında yumuşak bir çizgi ve yuvarlak ölçek değerleri. Grafiğin üstünde gezince büyük sayı o güne geçiyor. Diskin bu hızla ne zaman dolacağı da yazıyor
- HTML raporu yenilendi: disk doluluğu ve paylar çubukla gösteriliyor, alt klasörler ait oldukları klasörün altında, dosyalarda ad önde ve klasör altında. Uygulamanın dilinde yazılıyor, koyu temaya uyuyor, yazdırılabiliyor
- CSV raporunda okunur boyut ve tarih sütunları var, ayraç kullanıcının bölgesine uyuyor. `modified_unix` sütununun yerini `modified` aldı

**Düzeltildi**
- CSV raporundaki Türkçe harfler Excel'de bozuk açılabiliyordu
- İnternetten indirilen Mac uygulaması "hasarlı" uyarısı verip açılmayabiliyordu

**Henüz denenmedi**
- CSV dosyası gerçek Excel'de açılmadı
- Windows uygulaması gerçek bir bilgisayarda, Mac uygulaması Intel işlemcide elle denenmedi

## 0.12.5 (24 Aralık 2026)

Paket: `GigaBelly_0.12.5_aarch64.dmg` (Apple Silicon, imzasız)

**Eklendi**
- Başarımlar 16'dan 41'e çıktı ve dört gruba ayrıldı: Temizlik, Tarama, Gizli, Yazılımcılara. Çoğu günlere, haftalara ya da toplam miktara yayılıyor, ne kadar kaldığı kartın üstünde görünüyor
- Yazılımcılara özel olanlar ayrı duruyor ve toplama girmiyor

**Değişti**
- Tek tıkla ya da ilk kullanımda açılan başarımlar kalktı (ilk tarama, ilk temizlik, ilk sifon gibi). Disk boyutuna bağlı olanlar da kalktı, küçük diskli bilgisayarda açılamıyorlardı
- Trophy Fridge sayfasında kar birikmiyor

**Düzeltildi**
- "Özel diyetisyen" başarımı (100 GB temizle) kaydedilmiyor, bildirimi de çıkmıyordu

**Henüz denenmedi**
- Haftalara ve aylara yayılan başarımlar gerçek kullanımda beklenerek denenmedi

## 0.12.4 (24 Aralık 2026)

Paket: `GigaBelly_0.12.4_aarch64.dmg` (Apple Silicon, imzasız)

**Düzeltildi**
- Windows'ta OneDrive'a ya da başka diske taşınmış Masaüstü, Belgeler, İndirilenler, Resimler, Müzik ve Videolar klasörleri artık yeni yerlerinde de korunuyor. İçindekiler eskisi gibi seçilebiliyor
- Windows'ta İndirilenler klasörü taşınmışsa eski kurulum dosyaları yeni yerinde aranıyor
- Tarih ve sayılar İngilizce arayüzde kullanıcının bölgesine göre yazılıyor. Önceden herkes ABD biçimini görüyordu

**Eklendi**
- Belly Diet Windows'ta iPhone yedeklerini, Dev Calories uv, Yarn ve Go önbelleklerini buluyor
- Benzer fotoğraf aramasında açılamayan HEIC fotoğrafların sayısı yazıyor

**Henüz denenmedi**
- Windows değişiklikleri gerçek bir Windows bilgisayarda çalıştırılmadı

## 0.12.3 (24 Aralık 2026)

Paket: `GigaBelly_0.12.3_aarch64.dmg` (Apple Silicon, imzasız)

**Eklendi**
- Belly Check'te aşağı kaydırıp Belly'yi görünmez yapınca, pencerenin üstünden baş aşağı bakıyor, yalnızca gözleri ve beresi görünüyor. Beresi düşüyor, görüldüğünü anlayınca içine atlayıp yerine dönüyor. Sarkarken hafifçe, titremeden sallanıyor. Üstüne tıklamak ya da yaklaşmak onu daha erken yakalıyor. En fazla 75 saniyede bir oluyor, şakalar kapalıysa hiç olmuyor

**Değişti**
- Kayıtlı tarama parça parça okunup yazılıyor. Açılışta aynı listenin iki kopyası bellekte durmuyor (2,5 milyon dosyada en yüksek kullanım 335 MB yerine 176 MB)
- Pencere kapalıyken dosya listesi bellekten bırakılıyor, pencere açılınca geri yükleniyor (yaklaşık 0,15 saniye)
- Kar ve Belly tek döngüde çiziliyor, hareket azken yarı hızda. Kar yalnızca durduğu yer kadar bellek kullanıyor. Belly Check ekranında işlemci yükü yarıya yakın azaldı

## 0.12.2 (24 Aralık 2026)

Paket: `GigaBelly_0.12.2_aarch64.dmg` (Apple Silicon, imzasız)

**Değişti**
- "Bana yer lazım" düğmesi kalktı. Aynı seçim artık yeşil kutunun açtığı listenin üstünde: Hepsi, 5, 10, 20 ya da 50 GB
- Yeşil kutudaki miktar, açık olduğu için silinemeyecek önbellekleri saymıyor
- "Yalnızca buradan attıklarım" ayrı bir düğme değil, "Sifonu çek"in içinde bir seçenek. Çöpte başka bir şey yoksa sorulmuyor
- The Toilet'te geri alınabilecek temizlikler ve başka diske taşınanlar tek bir "Geçmiş" listesinde

## 0.12.1 (24 Aralık 2026)

Paket: `GigaBelly_0.12.1_aarch64.dmg` (Apple Silicon, imzasız)

**Düzeltildi**
- Tam Disk Erişimi verilmemişse çöp boşken de "Sifonu çek" düğmesi açık kalıyordu. Çöpün boş olduğu artık izin olmadan da anlaşılıyor. Boyut için izin hâlâ gerekiyor
- Çöpte yalnızca Finder'ın gizli dosyası kaldığında çöp dolu sayılıyordu
- Çöp boyutuna iCloud Drive'ın çöpü de giriyor

## 0.12.0 (24 Aralık 2026)

Paket: `GigaBelly_0.12.0_aarch64.dmg` (Apple Silicon, imzasız)

**Eklendi**
- **Yalnızca buradan attıklarımı sil.** The Toilet sayfasında GigaBelly ile atılanlar ayrıca, kalıcı olarak silinebiliyor. Çöpteki diğer şeyler kalıyor. Kendi onayı var, geri alınamıyor
- **Bana yer lazım.** Belly Check'te kaç GB gerektiği söyleniyor, liste yokluğu en az hissedileceklerden başlayarak hazırlanıyor. Yetmezse kalanı işaretsiz gösteriliyor. Açık uygulamaların önbelleği listeye girmiyor
- **Ne büyümüş?** Disk dolunca bildirim en çok büyüyeni de söylüyor ("En çok Docker: 18 GB"). Bir günde 10 GB artarsa olağan tarama günü beklenmeden bakılıyor. Belly Check'te de yazıyor
- **Başka diske taşı.** Seçilenler kopyalanıyor, kopya aslıyla karşılaştırılıyor, aslı ancak ondan sonra çöpe gidiyor. Taşınanların listesi The Toilet sayfasında

**Değişti**
- Son on yerine son elli temizlik geri alınabiliyor
- Weight History aynı artışı iç içe klasörlerde tekrar tekrar yazmıyor. Artışın asıl yerini gösteriyor, yeni oluşan klasörleri de sayıyor

**Henüz denenmedi**
- Taşıma ExFAT, FAT32 ve APFS biçiminde sanal disklerle denendi. Gerçek bir harici diskle ve gerçek bir Windows bilgisayarda denenmedi
- Ani artış bildirimi gerçek bir artışla denenmedi

## 0.11.1 (24 Aralık 2026)

Paket: `GigaBelly_0.11.1_aarch64.dmg` (Apple Silicon, imzasız)

**Düzeltildi**
- Açık bir uygulamanın önbelleği çöpe taşınabiliyordu. Artık "önce kapat" deniyor, onaydan sonra açılan uygulama da fark ediliyor
- Üzerinde çalışılan projelerin `node_modules` ve derleme klasörleri "kendini yeniler" diye sunuluyordu. Son iki haftada değişen projeler artık ayrı bir satırda, işaretsiz duruyor
- Kopyalarda kalması önerilen dosya bazen İndirilenler'deki oluyordu. Artık önce yerine konmuş olan, sonra adı kopyaya benzemeyen, en son da eski olan seçiliyor
- "Disk ... sonra dolar" tahmini tek bir temizlik ya da büyük indirme yüzünden şaşıyordu. Artık son dört ayın olağan hızına bakıyor, en az dört tarama ve bir hafta istiyor
- Doluluk uyarısı yalnızca ana diske bakıyordu. Artık taradığın diğer diskler için de geliyor
- Kendi kendine tarama, son taranan yeri değil son bakılan yeri tarıyordu
- Weight History, aynı ada ya da harfe takılan iki diski karıştırabiliyordu. Bu sürümden önceki kayıtlarda disk bilgisi yok, onlar ayrılamıyor

**Henüz denenmedi**
- Önbellek koruması testte sahte bir uygulamayla denendi, Chrome ya da Slack ile değil
- 0.11.0'daki liste hâlâ geçerli

## 0.11.0 (24 Aralık 2026)

Paket: `GigaBelly_0.11.0_aarch64.dmg` (Apple Silicon, imzasız)

**Eklendi**
- **Windows'ta geri alma.** Son on temizlik, Mac'teki gibi Geri Dönüşüm Kutusu'ndan eski yerine dönüyor. Kutudaki dosyanın aynı dosya olduğu doğrulanıyor, hiçbir şeyin üstüne yazılmıyor
- **Windows'ta uygulama kaldırma.** App Buffet programın kendi kaldırıcısını açıyor, klasörünü kendisi silmiyor. Program gerçekten kalktıktan sonra `AppData` içinde bıraktıklarını gösteriyor, hiçbirini önceden işaretlemiyor
- **Mac'te neyin taranacağını sorma.** İlk taramadan önce "her yere" (Tam Disk Erişimi) ya da "yalnızca seçtiklerime" (tek tek klasör) seçiliyor. Seçilmeyen klasörler taranmıyor
- **Birden çok disk.** Son beş yerin taraması ayrı saklanıyor ve tek tıkla aralarında geçiliyor. Takılı olmayan disk soluk görünüyor
- **Yeni sürüm haberi.** Günde bir kez GitHub'daki son sürüm numarasına bakılıyor. Hiçbir şey kendiliğinden inmiyor ya da kurulmuyor, ayarlardan kapatılabiliyor

**Değişti**
- Uygulama artık internete çıkıyor, ama yalnızca sürüm numarasına bakmak için
- GitHub, Google Cloud, Azure, Docker, rclone ve 1Password komut satırı araçlarının giriş bilgileri de silinemiyor
- Mac'te çöp boyutuna diğer disklerin çöpü de giriyor
- Weight History ekrandaki diskin geçmişini gösteriyor

**Henüz denenmedi**
- Windows'a eklenenlerin hiçbiri gerçek bir Windows bilgisayarda denenmedi. Otomatik testleri GitHub'da çalışıyor
- Mac'te izin sorusu örnek verilerle denendi, gerçek izin penceresiyle değil
- Yeni sürüm haberi, depo herkese açılıp ilk sürüm yayınlanınca çalışır
- 0.10.9'daki liste hâlâ geçerli

## 0.10.9 (24 Aralık 2026)

Paket: `GigaBelly_0.10.9_aarch64.dmg` (Apple Silicon, imzasız)

**Değişti**
- **Belly elde taşınırken artık yumuşak.** Sağa sola sallanınca gövdesi elin gerisinde kalıp kıvrılıyor, yukarı çekilince uzuyor, bırakılınca dalgalanarak duruluyor. Gözleri, beresi ve küpü eskisi gibi sert

**Düzeltildi**
- Çok sallanınca bere ters dönüp öyle kalıyordu. Artık en fazla yana yatıyor, elde ve havada başına daha sıkı tutunuyor ve her seferinde düz oturuyor

**Proje**
- Koddaki bütün yorumlar açık kaynak için sade teknik dille yeniden yazıldı, yazım kuralları CONTRIBUTING.md'de
- Berenin ters dönmediğini 400 rastgele sallamayla deneyen yeni bir test

**Henüz denenmedi**
- Taşıma hissi benzetilmiş fare hareketiyle, uygulamanın kullandığı motorda denendi; gerçek elle ve paketin kendi penceresinde değil
- 0.10.8'deki liste hâlâ geçerli

## 0.10.8 (24 Aralık 2026)

Paket: `GigaBelly_0.10.8_aarch64.dmg` (Apple Silicon, imzasız)

**Eklendi**
- **iCloud uyarısı.** Seçilenlerin içinde iCloud, Dropbox, OneDrive ya da Google Drive'da duran bir şey varsa onay ekranı bunun diğer cihazlardan da silineceğini söylüyor. O öğeler listenin başında, yanlarında hizmetin adı yazıyor. iCloud'a bağlı Masaüstü ve Belgeler de buna dahil
- **Son on temizlik geri alınabiliyor.** Eskiden yalnızca sonuncusu hatırlanıyordu. The Toilet'te "Daha önceki temizlikler" altında tarih ve boyutlarıyla duruyorlar. Bir öğenin klasörü daha sonra çöpe gittiyse önce onun geri alınması isteniyor. Yalnızca Mac'te

**Düzeltildi**
- Ayar dosyası bozulursa "Dokunulmayacaklar" listesi sessizce boşalıyordu. Artık yedeği tutuluyor ve oradan geri geliyor. O da okunamazsa uygulama bunu söylüyor ve sen listeyi gözden geçirene kadar hiçbir şey silmiyor

**Proje**
- Açık kaynağa hazırlık: GPL-3.0 lisansı, İngilizce README, katkı ve güvenlik sayfaları, GitHub Sponsors bağlantısı

**Henüz denenmedi**
- iCloud'a bağlı bir Masaüstü ya da Belgeler klasörü (bu Mac'te kapalı), gerçek Dropbox, OneDrive ve Google Drive klasörleri
- Yeni ekranlar uygulamanın kullandığı motorda uydurma verilerle denendi, paketin kendi penceresinde değil
- 0.10.7, 0.10.6 ve 0.10.3'teki listeler hâlâ geçerli

## 0.10.7 (24 Aralık 2026)

Paket: `GigaBelly_0.10.7_aarch64.dmg` (Apple Silicon, imzasız)

**Eklendi: kış**
- Her yıl 15 Aralık - 15 Ocak arasında kendiliğinden kar yağıyor. Sonrasında kar da düğmesi de kayboluyor
- Kar, Belly Check'te yeşil kutunun üstünde yarım dakikada birikiyor. Diğer sayfalarda en üstteki kutuda ince bir tabaka var ve daha az yağıyor. Kutusu olmayan sayfalarda yalnızca yağıyor
- Fareyle karın üstünden geçince kar topu oluşuyor. Tutulup yuvarlanıyor, fırlatılınca dağılıyor, uzun süre durursa olduğu yere yayılıyor
- Yakındaki kar taneleri farenin rüzgârıyla savruluyor
- Logonun yanındaki kar tanesi karı açıp kapatıyor, seçim hatırlanıyor. "Hareketi azalt" açıkken kar sabit duruyor

**Değişti: yılbaşı**
- 0.10.6'daki titreme ve zıplamanın yerine yaklaşık 20 saniyelik bir gösteri geldi: parti şapkası, sesli düdük, havai fişekler, gökyüzünde yeni yıl ve Belly'nin dileği. Sonunda hiçbir şey olmamış gibi yapıyor
- Uygulama gece yarısı açıksa son on saniyeyi sayıyor. Değilse 1-7 Ocak arasındaki ilk açılışta bir kez oynuyor. Bilgisayarın kendi saatine göre
- "Geç" düğmesi basılı tutulup çevresi dolunca gösteriyi kapatıyor
- "Hareketi azalt" açıkken yalnızca "Mutlu yıllar!" yazıyor. "Belly'nin yorumları" kapalıyken hiç çıkmıyor

**Henüz denenmedi**
- Kar ve gösteri uygulamanın kullandığı motorun aynısında, uydurma verilerle denendi, paketin kendi penceresinde değil. Düdük ve fişek sesi pakette dinlenmedi
- 0.10.6 ve 0.10.3'teki listeler hâlâ geçerli

## 0.10.6 (24 Aralık 2026)

Paket: `GigaBelly_0.10.6_aarch64.dmg` (Apple Silicon, imzasız)

**Eklendi: Belly'nin on iki yeni numarası**
- **Silme düğmesi.** Fare yaklaştıkça heyecandan titriyor, basmadan uzaklaşınca çöküyor
- **Yakalanma.** Başka pencereye geçince bloğuna uzanıyor, dönünce donup kalıyor
- **Tutup fırlatma.** Slime gibi uzuyor, yerden kopuyor, tutulduğu yerden sallanıyor. Kenarlara çarpınca ezilip sekiyor, zıplayarak yerine dönüyor
- **Geri al.** Tam hafiflemişken küpler geri geliyor, yuttukça şişiyor
- **App Buffet'te saklanma.** Logoların arasına "Normal Uygulama" olarak giriyor. Basınca kendini ele veriyor, kaldırma penceresi açılmıyor
- **Logo kapma.** Kaldırılan uygulamanın logosunu havada kapıp çiğniyor
- **Clone Army.** Yanına bir klonu çıkıyor, onu taklit ediyor ve sonunda foyası ortaya çıkıyor
- **Big Boys.** En büyük dosyalardan biri seçilince küpünü kaldırmaya çalışıp altında eziliyor
- **Bere kazası.** Beresi gözlerine iniyor, yalpalayıp silkeleniyor
- **Fare avı.** Sinip imlece atlıyor, ıskalıyor, hiç denememiş gibi yapıyor
- **Gece hali.** Gece yarısından sabah beşe kadar, fare durunca ayakta uyukluyor
- **Yılbaşı.** 31 Aralık'ın son on saniyesinde titriyor, 00.00'da çıldırıyor. O an görmeyen 1 Ocak'ta uygulamayı açınca görüyor

"Hareketi azalt" açıkken bu numaralar yok. "Belly'nin yorumları" kapalıyken saklanma, logo kapma, klon ve son dört numara da kapalı.

**Henüz denenmedi**
- Numaralar uydurma verilerle, uygulamanın kullandığı motorun aynısında denendi, paketin kendi penceresinde değil. Özellikle yakalanma (pencere değiştirme) gerçek uygulamada görülmeli
- 0.10.3'teki liste hâlâ geçerli

## 0.10.5 (24 Aralık 2026)

Paket: `GigaBelly_0.10.5_aarch64.dmg` (Apple Silicon, imzasız)

**Değişti**
- Simgeler yeniden çizildi, 0.10.4'teki renkli kareler gitti. Dosyalar köşesi kıvrık beyaz kâğıt, türü ortadaki küçük işaret söylüyor. Klasör tek renk mavi ve iki katman

**Henüz denenmedi**
- 0.10.3'teki liste hâlâ geçerli

## 0.10.4 (24 Aralık 2026)

Paket: `GigaBelly_0.10.4_aarch64.dmg` (Apple Silicon, imzasız)

**Değişti**
- Klasör, disk ve dosya simgeleri baştan çizildi: içinden kâğıt görünen katmanlı klasör, her dosya türüne kendi renginde bir simge. Bütün listelerde ve silme onayında aynı takım
- Arşiv ve "geri kalan" renkleri biraz canlandı

**Henüz denenmedi**
- 0.10.3'teki liste hâlâ geçerli

## 0.10.3 (24 Aralık 2026)

Paket: `GigaBelly_0.10.3_aarch64.dmg` (Apple Silicon, imzasız)

**Değişti**
- Uygulama kaldırma tek kutuda ilerliyor: seç, onayla, bitti. Onaydan "Geri" ile seçime dönülüyor, işaretler yerinde kalıyor
- Kutular sadeleşti: solda logo, altında kısa satırlar. Satırlar sırayla geliyor, işaret değişince düğmedeki boyut akarak değişiyor
- Onayda neyin gideceği simgesiyle görünüyor, "Evet"e basınca simgeler küçülerek kayboluyor
- "Listeyi gör" düğmesinin çevresindeki yeşil kenar ince bir çizgi kadar

**Henüz denenmedi**
- 0.10.0'daki liste geçerli, gerçek bir uygulamayı kaldırma hariç: o 0.10.2 ile çalıştı

## 0.10.2 (24 Aralık 2026)

Paket: `GigaBelly_0.10.2_aarch64.dmg` (Apple Silicon, imzasız)

**Eklendi**
- App Buffet'te uygulamaların kendi logoları ve arama kutusu

**Değişti**
- App Buffet baştan tasarlandı: liste yerine logolu bir ızgara. Uygulamaya tıklayınca neyin ne kadar yer kapladığını ve neyin gideceğini gösteren bir kart açılıyor. Adlar ve logolar hemen geliyor, boyutlar ölçüldükçe ekleniyor
- Belly Check'teki "Listeyi gör" düğmesi yeşil kutunun boyuna yakın, çevresinde eşit bir yeşil kenar var

**Kaldırıldı**
- 0.10.1'de gelen, başlığın arkasındaki yeşil geçiş
- Sağa sola gidip gelen yükleme çubuğu

**Henüz denenmedi**
- 0.10.0'daki liste hâlâ geçerli

## 0.10.1 (24 Aralık 2026)

Paket: `GigaBelly_0.10.1_aarch64.dmg` (Apple Silicon, imzasız)

**Değişti**
- Big Boys'taki tür düğmeleri tek düğmede toplandı. Basınca her tür rengi ve boyutuyla listeleniyor, oklarla da gezilebiliyor. Belly Map'teki arama filtresinde de aynısı var
- Sayfaların üstünde, başlığın arkasında hafif yeşil bir geçiş var. Açık ve koyu temada ayrı ayarlandı

**Henüz denenmedi**
- 0.10.0'daki liste hâlâ geçerli

## 0.10.0 (24 Aralık 2026)

Paket: `GigaBelly_0.10.0_aarch64.dmg` (Apple Silicon, imzasız)

**Eklendi**
- **Son tarama saklanıyor.** Uygulama açılınca harita ve listeler hazır geliyor, yanında tarama tarihi ve "Yenile" var. Tarama eskiyse silmeden önce klasörlere yeniden bakılıyor, değişmiş olan onayda belirtiliyor
- **Geri al.** Son temizlik tek düğmeyle yerine dönüyor (temizlik kartında ve The Toilet'te). Yerinde yeni bir dosya varsa üstüne yazılmıyor. Yalnızca Mac'te
- **App Buffet.** Uygulamayı önbelleği ve ayarlarıyla birlikte kaldırıyor, son açılış tarihini gösteriyor, silinmiş uygulamaların artıklarını buluyor. Ayarlar ve veriler kendiliğinden seçilmiyor. Yalnızca Mac'te
- **Önizleme.** Boşluk tuşu dosyayı açmadan gösteriyor. Yalnızca Mac'te
- **Benzer fotoğraflar.** Clone Army'de ikinci sekme: küçültülmüş, düzenlenmiş, peş peşe çekilmiş kareler. Hiçbiri kendiliğinden seçilmiyor
- **Dokunulmayacaklar listesi.** Sağ tıkla "Buna hiç dokunma" ya da "Taramalara katma". Liste Ayarlar'da
- **Diske göz kulak ol.** Menü çubuğunda kalma, bilgisayarla açılma, kendi kendine tarama, disk dolunca bildirim. Kapalı geliyor, Ayarlar'dan açılıyor
- Aramada boyut, tarih ve tür filtresi. "sisko" yazınca "şişko" da bulunuyor
- Sağ tık menüsü ve kısayollar: ⌘F ara, ⌘R yenile, ⌘⌫ seçileni çöpe taşı (önce sorar), ⌘, ayarlar, oklarla gezinme
- Klasörü pencereye bırakınca taranıyor
- Yeni temizlik kuralları: Chrome, Edge, Brave ve Vivaldi'nin bütün profilleri, Firefox (Windows), Slack, Discord ve VS Code gibi uygulamaların önbellekleri, bun, yarn, torch. pnpm deposu ve yerel Time Machine kopyaları bilgi olarak

**Düzeltildi**
- Clone Army'de kopyalar tek tek silinince sonuncusu da silinebiliyordu. Artık her durumda en az biri kalıyor
- Çalışan bir programın klasörü çöpe taşınabiliyordu. Artık önce kapatman isteniyor
- Atlanan klasörler değişince Weight History bunu kilo kaybı saymıyor

**Henüz denenmedi**
- Gerçek bir uygulamayı kaldırma (liste gerçek uygulamalarla, silme uydurma dosyalarla denendi)
- Bilgisayarla birlikte açılma, bildirimlerin görünmesi, haftalık taramanın kendiliğinden başlaması
- Klasörü fareyle pencereye bırakma
- Çöpün gerçekten boşalması, gerçek bir Windows makine (kod orada derleniyor ama çalıştırılmadı)

## 0.9.7 (24 Aralık 2026)

Paket: `GigaBelly_0.9.7_aarch64.dmg` (Apple Silicon, imzasız)

**Değişti**
- Belly'nin sifon sahnesi baştan yapıldı. Rüzgâr çizgileri ve resmin olduğu yerde dönüp küçülmesi kalktı. Artık suya ayaküstü atlıyor, batıp çıkıyor, akıntıyla dolanıyor. Gider açılınca yumuşayıp ayaklarından başlayarak uzayıp deliğe akıyor, beresi suda kalıp en son gidiyor
- Suyun altında kalan yeri mavileşiyor, su çizgisinde köpük var, klozetin ön kenarı onu örtüyor

**Düzeltildi**
- "Evet" deyince animasyon Finder'ın cevabını bekliyordu, donmuş gibi duruyordu. Artık kol hemen iniyor ve su dönüyor; Finder oyalanırsa Belly suda dönmeye devam ediyor, su ancak çöp gerçekten boşalınca gidiyor
- İzin verilmezse su duruluyor, Belly sudan çıkıp uyarının yanına geliyor

**Henüz denenmedi**
- Uygulamanın kendi penceresinde (aynı motorla ayrı bir pencerede, sahte veriyle bakıldı)
- Gerçek çöpün boşalması, gerçek bir Windows makine, "Ayarları aç" düğmesi

## 0.9.6 (23 Aralık 2026)

Paket: `GigaBelly_0.9.6_aarch64.dmg` (Apple Silicon, imzasız)

**Düzeltildi**
- Klozetteki su bir süre sonra ya da tıklanınca diken diken oluyordu. Su hesabı baştan yazıldı: su ne artıyor ne eksiliyor, duvardan yansıyan dalga güçlenmiyor, her çalkantı sonunda duruluyor

**Değişti**
- Su gerçeğe daha yakın: uzun dalgalar öne geçiyor, küçükler önce sönüyor, fazla dikleşen dalga kırılıyor. Hızlı tıklayınca kütle hâlinde çalkalanıyor
- Boş klozette de biraz daha çok su var

**Eklendi**
- Suyu zorlayan kalıcı bir test (`npm test` içinde): on dakika bekleme, saniyede altmış tıklama, sifon sırasında tıklama

**Henüz denenmedi**
- Uygulamanın kendi penceresinde (aynı motorla ayrı bir pencerede bakıldı)
- Gerçek çöpün boşalması, gerçek bir Windows makine, "Ayarları aç" düğmesi

## 0.9.5 (23 Aralık 2026)

Paket: `GigaBelly_0.9.5_aarch64.dmg` (Apple Silicon, imzasız)

**Eklendi**
- Klozetteki su dalga hesabıyla hareket ediyor: fareyle dokununca dalgalanıyor, tıklayınca sıçrıyor, bloklar üstünde yüzüyor
- Sifon çekilince kol iniyor, su dönüp girdap oluyor, bloklar kapılıyor, su boşalıp yeniden doluyor. GB sayısı suyla birlikte sıfıra iniyor
- "Emin misin" sorusunda Belly klozetin yanına gelip soruyor. Onaylayınca seviniyor, suya atlıyor, rüzgârla döne döne uzayıp küçülerek kayboluyor ve köşesinden geri çıkıyor

**Değişti**
- Sifon animasyonu ancak çöp gerçekten boşalınca başlıyor. İzin verilmezse su yerinde kalıyor
- "Hareketi azalt" açıksa bu animasyonlar oynamıyor

**Henüz denenmedi**
- Uygulamanın kendi penceresinde (aynı motorla ayrı bir pencerede, sahte veriyle bakıldı)
- Gerçek çöpün boşalması, gerçek bir Windows makine, "Ayarları aç" düğmesi

## 0.9.4 (23 Aralık 2026)

Paket: `GigaBelly_0.9.4_aarch64.dmg` (Apple Silicon, imzasız)

**Eklendi**
- Uyarı ya da başarım kartı çıkınca köşedeki Belly kartın arkasına geçip üstünden bakıyor: yazıyı okuyor, saklanıp fırlıyor, sallanıp göz kırpıyor. Dürtünce kartın arkasına siniyor, kart kapanınca köşesine dönüyor

**Değişti**
- Uyarı ve başarım kartları hafif saydam, arkası buzlu cam gibi. Sistemde "Saydamlığı azalt" açıksa düz renk

**Düzeltildi**
- Kartlar bir anda beliriyordu. Artık köşeden büyüyerek geliyor, içindekiler sırayla beliriyor, giderken köşeye küçülüyor
- Belly hareket ederken beresi ve kenarları düz çizgiyle kesiliyordu
- Ana sayfaya geçerken köşedeki Belly bir anda yok oluyordu

**Henüz denenmedi**
- Yeni kartlar ve Belly uygulamanın kendi penceresinde (aynı motorla ayrı bir pencerede bakıldı)
- Gerçek bir Windows makine, gerçek temizlik, çöpün gerçekten boşalması, "Ayarları aç" düğmesi

## 0.9.3 (23 Aralık 2026)

Paket: `GigaBelly_0.9.3_aarch64.dmg` (Apple Silicon, imzasız)

**Eklendi**
- Hata uyarılarında çözüm düğmesi: Ayarları aç, İzin ver, Çöpü aç, Yeni tarama
- Açılışta hata olursa düz metin yerine "Yeniden dene" düğmeli bir ekran

**Düzeltildi**
- Sistemin ham hata metinleri ("execution error… -1743" gibi) artık ekranda görünmüyor. Her hatanın Belly'nin ağzından kısa bir sözü ve altında açık bir açıklaması var. Şakalar kapalıysa düz başlık çıkıyor
- Aynı hata üst üste birkaç kez gösterilmiyor. Üzerine gelince uyarı kapanmadan bekliyor

**Henüz denenmedi**
- Finder iznini gerçekten reddedip yeni uyarıyı uygulama penceresinde görme, "Ayarları aç" düğmesinin doğru sayfayı açması
- Windows'taki hata karşılıkları (o kod Mac'te derlenmiyor)
- Uygulama penceresinden gerçek temizlik, çöpün gerçekten boşalması

## 0.9.2 (23 Aralık 2026)

Paket: `GigaBelly_0.9.2_aarch64.dmg` (Apple Silicon, imzasız)

**Değişti**
- Klozetin gölgesi yumuşak ve katmanlı: temas noktasında koyu, uzaklaştıkça eriyor. Koyu temada zemine hafif ışık düşüyor
- Klozette ince parlamalar, oturağın altında aralık ve rezervuara düşen gölge

**Henüz denenmedi**
- Gerçek bir Windows makinede çalıştırma
- Uygulama penceresinden gerçek temizlik, "Sifonu çek"

## 0.9.1 (23 Aralık 2026)

Paket: `GigaBelly_0.9.1_aarch64.dmg` (Apple Silicon, imzasız)

**The Toilet baştan çizildi**
- Hafif yandan görünen, hacimli bir klozet: Belly ile aynı kil dokusu, rezervuarda beredeki yeşil etiket, turuncu sifon kolu
- Belly'nin küpleri suda yüzer. Çöp doldukça su yükselir
- Sifon çekilince kol iner, küpler dönerek gider, ardından temiz su dolar

**Düzeldi**
- Sifon çekilince küpler animasyon bitmeden kayboluyordu
- Onay yazısı açılınca klozet yana kaymıyor

**Henüz denenmedi**
- Gerçek bir Windows makinede çalıştırma
- Uygulama penceresinden gerçek temizlik, "Sifonu çek"

## 0.9.0 (23 Aralık 2026)

Paket: `GigaBelly_0.9.0_aarch64.dmg` (Apple Silicon, imzasız)

**Boş sayfalar artık boş değil**
- Tarama yapılmadan açılan sayfalarda sol alttaki Belly yerinden kalkıp ortaya kayar, sayfadan çıkınca köşesine döner. Yolda savrulur, varınca toparlanır
- Sekiz sayfanın her birinde ayrı bir inkârı var ("Tartı bozuk.")
- Tarama doğrudan bu sayfalardan başlatılabilir. Tarama sürerken aynı yerde ilerleme görünür
- "Belly'nin yorumları" kapalıysa sade metin görünür. "Hareketi azalt" açıksa Belly kaymadan yerine geçer

**Henüz denenmedi**
- Gerçek bir Windows makinede çalıştırma
- Uygulama penceresinden gerçek temizlik, "Sifonu çek"

## 0.8.1 (23 Aralık 2026)

Paket: `GigaBelly_0.8.1_aarch64.dmg` (Apple Silicon, imzasız)

**Düzeldi**
- Bere uçarken kâğıt gibi görünmüyor: örgülü içi, kalın arka kenarı ve derinliği var. Yükseldikçe içi daha çok görünür, kafa gerçekten içinden çıkar
- Bere uçunca ortaya çıkan kafa yuvarlandı, köşe kırıkları gitti

**Henüz denenmedi**
- Gerçek bir Windows makinede çalıştırma
- Uygulama penceresinden gerçek temizlik, "Sifonu çek"

## 0.8.0 (23 Aralık 2026)

Paket: `GigaBelly_0.8.0_aarch64.dmg` (Apple Silicon, imzasız)

**Yazı tipleri**
- Her yazı tipinin tek görevi var: logo DynaPuff; başlıklar, büyük sayılar ve Belly'nin sözleri Nunito; menü, düğme ve dosya listeleri sistem yazısı (Windows'ta Geist)
- Dağınık yazı boyutları dokuz basamaklı tek ölçekte toplandı

**Renkler**
- Marka rengi turuncu kaldı ama artık her yerde değil: klasörler nötr, videolar turkuaz
- Kalıcı silme düğmesi koyu kırmızı, turuncu düğmelerle karışmıyor
- Dosya türü renkleri renk körlüğünde de ayrılacak şekilde yenilendi
- Açık temada klavye odak çerçevesi daha belirgin

**Marka**
- Küçük boyutlarda uygulama simgesi daha okunaklı: Belly büyük, beresi sade
- Slogan Ayarlar sayfasında: "Senin diskin. Onun öğle yemeği."
- Pencere başlığı `GigaBelly`
- Kiloyla ilgili üç şaka değişti
- HTML raporu marka rengini `brand.ts` dosyasından alıyor

**Henüz denenmedi**
- Gerçek bir Windows makinede çalıştırma
- Uygulama penceresinden gerçek temizlik, "Sifonu çek"

## 0.7.0 (23 Aralık 2026)

Paket: `GigaBelly_0.7.0_aarch64.dmg` (Apple Silicon, imzasız)

**Belly artık her seferinde aynı şeyi yapmıyor**
- **Dokununca 8 farklı tepki:** jöle, irkilme, gıdıklanma, kaçma, bere uçurma, ölü taklidi, ters bakış, baş dönmesi. Aynı tepki üst üste gelmez. Çok dürtersen huysuzlaşır.
- **Duygularda 16 küçük sahne:** her duygu tek döngü yerine üç dört sahneyi karışık oynar.
- **Tıklamak hareketi başa sarmaz:** her dokunuş o anki harekete itme ekler, hiçbir şey ışınlanmaz.
- **Bere gerçek bir cisim:** ağırlığı var, sert harekette kafadan kopar, bir kenarının üstüne düşüp yerine oturur.
- **Küp ve tükürülen parçalar** da aynı fizikle hareket eder.
- Konuşma balonuna üç yeni söz eklendi, aynı söz üst üste gelmez.

**Henüz denenmedi**
- Gerçek bir Windows makinede çalıştırma
- Uygulama penceresinden gerçek temizlik, "Sifonu çek"

## 0.6.0 (23 Aralık 2026)

Paket: `GigaBelly_0.6.0_aarch64.dmg` (Apple Silicon, imzasız)

**Yeni maskot**
- `GigaBelly-Original.svg` esas alınarak vektör olarak yeniden çizildi: bereli, piksel ısırıklı, küpü yanında süzülen Belly
- Duygular yalnızca hareketle anlatılıyor: gövde yay fiziğiyle esniyor; bere, gözler ve küp şeklini hiç bozmuyor
- Disk doldukça ufacıktan kocamana büyüyor. Göbeğindeki yüzde yazısı kaldırıldı
- Uygulama simgesi yeni Belly

**Eklendi**
- Marka rengi tek satırda: `ui/src/brand.ts`. Düğmeler, bağlantılar, klasörler ve Belly'nin tonları ondan türüyor. Simge için `npm run icon`

**Henüz denenmedi**
- Gerçek bir Windows makinede çalıştırma
- Uygulama penceresinden gerçek temizlik, "Sifonu çek"

## 0.5.0 (23 Aralık 2026)

Paket: `GigaBelly_0.5.0_aarch64.dmg` (Apple Silicon, imzasız)

**Yeni kural**
- Açılan ve kapanan her şey küçük bir animasyonla hareket eder. Hareketlerin tamamı `ui/src/lib/motion.ts` içinde. Sistemde "hareketi azalt" açıksa kapanır.

**Değişti**
- Disk özeti baştan yapıldı: ortada Belly, tek büyük sayı ve ince depolama çubuğu. Adisyon kaldırıldı
- "Tüm dosyalar" baştan yapıldı: sütunlar yerine kayarak açılan, simgeli tek liste. Boyuta, tarihe ve ada göre sıralama eklendi
- Temizlik tek pencerede ilerliyor: liste, onay ve sonuç arasında kayarak geçiyor
- Mac'te Apple'ın sistem yazı tipi kullanılıyor, Windows'ta Geist
- Açık kalmış kurulum DMG'leri artık disk listesinde görünmüyor
- Yan menüye simge, listelere dosya simgesi ve yuvarlak seçim kutusu geldi

**Henüz denenmedi**
- Gerçek bir Windows makinede çalıştırma
- Uygulama penceresinden gerçek temizlik, "Sifonu çek"

## 0.4.0 (23 Aralık 2026)

Paket: `GigaBelly_0.4.0_aarch64.dmg` (Apple Silicon, imzasız)

**Değişti**
- "Tüm dosyalar" baştan yapıldı: renkli kutular yerine Finder gibi yan yana açılan sütunlar
- Disk özeti baştan yapıldı: Belly'nin yediklerini türlere göre gösteren adisyon, satırına basınca o dosyalar açılıyor
- Şüpheliye basınca Belly bahane uyduruyor, altında haritada göster, klasörde göster ve çöpe taşı düğmeleri çıkıyor
- Temizlik listesi sadeleşti: her tür tek satır, açıklama yalnızca satır açılınca, ikinci adımda liste tekrarlanmıyor

**Eklendi**
- Bütün taramada dosya ve klasör arama
- Önceki taramaya göre artış ve en az bir haftalık geçmiş varsa diskin ne zaman dolacağı tahmini

**Henüz denenmedi**
- Gerçek bir Windows makinede çalıştırma
- Uygulama penceresinden gerçek temizlik, "Sifonu çek"

## 0.3.0 (23 Aralık 2026)

Paket: `GigaBelly_0.3.0_aarch64.dmg` (Apple Silicon, imzasız)

**Değişti**
- Tek ve ince yazı ailesi: kalın başlık fontu ve daktilo görünümlü sayılar kalktı
- Kartların çoğu, arka plan parıltısı ve gereksiz renkler kalktı, yerlerine boşluk ve ince çizgiler geldi
- Belly Map: kutular yerine sakin baloncuklar, yalnızca en büyüğü renkli. Ayrıntılı görünüm yine "Tüm dosyalar" altında
- Yeşil kutu artık "Listeyi gör" diyor

**Eklendi**
- İki adımlı temizlik: önce tek tek işareti kaldırılabilen liste, sonra "Evet, çöpe taşı" onayı

**Henüz denenmedi**
- Gerçek bir Windows makinede çalıştırma
- Uygulama penceresinden gerçek temizlik, "Sifonu çek"

## 0.2.0 (23 Aralık 2026)

Paket: `GigaBelly_0.2.0_aarch64.dmg` (Apple Silicon, imzasız)

**Değişti**
- İsimler artık kendini anlatıyor: menüde ve sayfa başlıklarında Belly adının yanında düz adı da yazıyor (Clone Army, Kopya dosyalar)
- Sayfa açıklamaları önce ne işe yaradığını söylüyor, şaka sonra geliyor
- Belly Map baştan yapıldı: büyük, etiketli kutular, ufak öğeler tek kutuda, yanda yüzdeli liste, tek tıkla klasöre girme, geri düğmesi. Eski ayrıntılı görünüm "Tüm dosyalar" altında
- Belly Check baştan yapıldı: Belly sabıka duvarının önünde, turuncu çizgi disk doluluğunu gösteriyor

**Eklendi**
- Taramadan sonra "şu kadar yeri hemen geri alabilirsin" kartı

**Henüz denenmedi**
- Gerçek bir Windows makinede çalıştırma
- Bu paketin kendi penceresi (derlendi ve testlerden geçti, ama o sırada 0.1.0 açık olduğu için ayrıca başlatılamadı)
- Uygulama penceresinden gerçek temizlik, "Sifonu çek"

## 0.1.0 (23 Aralık 2026)

İlk sürüm. Paket: `GigaBelly_0.1.0_aarch64.dmg` (Apple Silicon, imzasız)

**Eklendi**
- Belly Check, Belly Map, Big Boys, Clone Army, Belly Diet, Dev Calories, Fossil Museum, The Toilet, Weight History, Chonk Report, Trophy Fridge, Belly Preferences
- Disk doldukça şişen, değiştirilebilir maskot ve dosya türüne göre inkârlar
- 16 yerel başarım
- Türkçe/İngilizce, koyu/açık tema, düz isimler, şakaları kapatma
- IT için salt okunur `belly` komutu (tablo, JSON, CSV, HTML)
- Çöp kutusuna taşıyan, sistem klasörlerini ve anahtarları koruyan temizlik

**Henüz denenmedi**
- Gerçek bir Windows makinede çalıştırma (yalnızca tip kontrolünden geçti)
- Uygulama penceresinden gerçek tarama ve temizlik (motor gerçek dosyalarla, arayüz sahte veriyle test edildi)
- "Sifonu çek"
