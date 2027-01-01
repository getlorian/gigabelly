import type { Mood } from '../mascot';
import type { Known } from './about';
import type { Item, Kind, Refusal } from './api';
import { count } from './format';
import { worth } from './space';
import { jokes, lang, type Section, type View } from './state.svelte';
import { daysLeft, type Point } from './trend';
import { brief } from './trouble';

export type Pair = readonly [en: string, tr: string];

/** Name of a page and a one-line subtitle, which may be empty. */
const PAGES: Record<View, readonly [Pair, Pair]> = {
  check: [['Overview', 'Genel bakış'], ['', '']],
  diet: [['Junk files', 'Gereksiz dosyalar'], ['Caches, logs and old installers you can throw away.', 'Atabileceğin önbellekler, günlükler ve eski kurulum dosyaları.']],
  map: [['Map', 'Harita'], ['Bigger means more space. Click a folder to look inside.', 'Büyük olan çok yer kaplıyor. İçine bakmak için klasöre tıkla.']],
  boys: [['Large files', 'Büyük dosyalar'], ['Your heaviest single files. He swallowed them whole.', 'Diskindeki en ağır dosyalar. Tek lokmada yutmuş.']],
  fossils: [['Old files', 'Eski dosyalar'], ['Big files you have not changed in years.', 'Yıllardır değiştirmediğin büyük dosyalar.']],
  clones: [['Duplicates', 'Kopyalar'], ['Finds identical files whatever their names, and photos that look alike.', 'Adı farklı olsa da birebir aynı dosyaları ve birbirine benzeyen fotoğrafları bulur.']],
  apps: [['Apps', 'Uygulamalar'], ['Removes an app together with what it left around.', 'Uygulamayı, etrafa bıraktıklarıyla birlikte kaldırır.']],
  toilet: [isWindows() ? ['Recycle Bin', 'Geri dönüşüm kutusu'] : ['Trash', 'Çöp sepeti'], ['Removed files wait here until you empty it.', 'Sildiklerin sen boşaltana kadar burada bekler.']],
  prefs: [['General', 'Genel'], ['', '']],
  weight: [['History', 'Geçmiş'], ['See what grew since your last scan. The scale does not lie, he does.', 'Son taramadan beri ne büyümüş, gör. Tartı yalan söylemez, o söyler.']],
  report: [['Report', 'Rapor'], ['Save the scan as a file, for your boss or your conscience.', 'Taramayı dosya olarak kaydet. Patronun için ya da vicdanın için.']],
  awards: [['Achievements', 'Başarımlar'], ['Small prizes. Kept on this computer only.', 'Ufak ödüller. Yalnızca bu bilgisayarda saklanır.']],
};
/** Names of the sections that have several pages. The others are named after their page. */
const SECTION_NAMES: Partial<Record<Section, Pair>> = {
  check: ['Clean up', 'Temizle'], map: ['Files', 'Dosyalar'], prefs: ['Settings', 'Ayarlar'],
};
function isWindows() {
  return navigator.userAgent.includes('Windows');
}

const S = {
  hello: ['Hi, I’m Belly.', 'Merhaba, ben Belly.'],
  hello_what: ['I show you what fills your disk and help you clear out what you don’t need.', 'Diskini neyin doldurduğunu gösterir, gereksizleri atmana yardım ederim.'],
  hello_safe: ['I remove nothing without asking. Your files never leave this computer.', 'Sormadan hiçbir şey silmem. Dosyaların bu bilgisayardan çıkmaz.'],
  hello_go: ['Let’s go', 'Başlayalım'],
  hello_later: ['You can change these later in the settings.', 'Bunları sonra ayarlardan değiştirebilirsin.'],
  who: ['Who ate my storage?', 'Diskimi kim yedi?'],
  who_plain: ['Find out what uses your disk', 'Diskini neyin doldurduğunu gör'],
  scan: ['Scan', 'Tara'],
  scan_pick: ['Pick a folder', 'Klasör seç'],
  rescan: ['New scan', 'Yeni tarama'],
  cancel: ['Cancel', 'Vazgeç'],
  stop: ['Stop', 'Durdur'],
  free: ['{a} free', '{a} boş'],
  scanning: ['Checking his stomach', 'Midesine bakılıyor'],
  files: ['{n} files', '{n} dosya'],
  suspects_plain: ['Largest items', 'En çok yer kaplayanlar'],
  show_map: ['Show in map', 'Haritada göster'],
  details: ['Details', 'Ayrıntılar'],
  v_full: ['Your disk is almost full', 'Diskin dolmak üzere'],
  v_full_sub: ['New files and updates may soon no longer fit. Time to make some room.', 'Yakında yeni dosyalar ve güncellemeler sığmayabilir. Biraz yer açma zamanı.'],
  v_low: ['Space is getting low', 'Yerin azalıyor'],
  v_low_sub: ['Nothing is wrong yet, but now is a good time to make some room.', 'Henüz bir sorun yok ama şimdi biraz yer açmak iyi olur.'],
  v_fine: ['You have enough space', 'Yerin yeterli'],
  v_fine_sub: ['There is no hurry. You can still clear out what you don’t need.', 'Acelen yok. İstersen gereksizleri yine de atabilirsin.'],
  v_plenty: ['You have plenty of space', 'Yerin bol'],
  v_plenty_sub: ['Nothing to worry about.', 'Dert edecek bir şey yok.'],
  v_numbers: ['{p}: {a} free, {u} full', '{p}: {a} boş, {u} dolu'],
  found_all: ['in all scanned files', 'taranan dosyaların toplamı'],
  win_title: ['You can free up {a}', '{a} yer açabilirsin'],
  win_go: ['Free up space', 'Yer aç'],
  promise: ['None of your own photos or documents are in it. If you change your mind, take it back out of the trash.', 'Kendi fotoğrafların ve belgelerin bunun içinde yok. Vazgeçersen çöpten geri alırsın.'],
  room_ask: ['Free up {a}?', '{a} yer açılsın mı?'],
  room_junk: ['Temporary app files', 'Uygulamaların geçici dosyaları'],
  room_junk_sub: ['Apps make them again when needed. They may open a little slower the first time.', 'Uygulamalar gerekince yeniden oluşturur. İlk açılışta biraz yavaş olabilirler.'],
  room_dev: ['Files of software projects', 'Yazılım projelerinin dosyaları'],
  room_dev_sub: ['Your own code stays. Before you go on with a project, you may have to install or build it again.', 'Kendi kodun kalır. Projeye devam etmeden önce yeniden kurman ya da derlemen gerekebilir.'],
  worth: ['Room for about {a} or {b}', 'Yaklaşık {a} ya da {b} sığar'],
  worth_photos: ['{n} photos', '{n} fotoğraf'],
  worth_songs: ['{n} songs', '{n} şarkı'],
  worth_hours: ['{n} hours of video', '{n} saatlik video'],
  guide_title: ['Your Mac needs your permission', 'Mac’in senden izin istiyor'],
  guide_sub: ['Without it, GigaBelly cannot see every folder. Your files never leave this computer.', 'İzin olmadan GigaBelly her klasörü göremez. Dosyaların bu bilgisayardan çıkmaz.'],
  guide_page: ['Full Disk Access', 'Tam Disk Erişimi'],
  guide_1: ['Open the settings with the button below.', 'Aşağıdaki düğmeyle ayarları aç.'],
  guide_2: ['Turn on the switch next to GigaBelly. Your Mac may ask for your password.', 'GigaBelly’nin yanındaki anahtarı aç. Mac parolanı sorabilir.'],
  guide_3: ['If your Mac wants to reopen the app, let it, then start the scan again.', 'Mac uygulamayı yeniden açmak isterse izin ver, sonra taramayı yeniden başlat.'],
  guide_open: ['Open the settings', 'Ayarları aç'],
  guide_again: ['Open the settings again', 'Ayarları yeniden aç'],
  guide_wait: ['Waiting for the switch. The scan then starts by itself.', 'Anahtarı açman bekleniyor. Sonra tarama kendiliğinden başlar.'],
  win_none: ['Nothing to clean up right now.', 'Şu an temizlenecek bir şey yok.'],
  full_free: ['Your disk is {p} full, {a} is free.', 'Diskinin {p} kadarı dolu, {a} boş.'],
  since_up: ['{a} more than at the previous scan.', 'Önceki taramadan beri {a} arttı.'],
  since_down: ['{a} less than at the previous scan.', 'Önceki taramadan beri {a} azaldı.'],
  forecast_m: ['At this pace the disk is full in about {n} months.', 'Bu hızla disk yaklaşık {n} ay sonra dolar.'],
  forecast_d: ['At this pace the disk is full in about {n} days.', 'Bu hızla disk yaklaşık {n} gün sonra dolar.'],
  who_did: ['Who did it?', 'Kim yaptı?'],
  by_type: ['By type', 'Türlere göre'],
  scan_mine: ['Scan my files', 'Dosyalarımı tara'],
  scan_some: ['Some of my files', 'Dosyalarımın bir kısmını tara'],
  my_files: ['My files', 'Dosyalarım'],
  spots: ['Scanned places', 'Taranan yerler'],
  place_off: ['Not connected', 'Takılı değil'],
  disk_use: ['{a} of {b}', '{a} / {b}'],
  ask_where: ['Where may Belly look?', 'Belly nerelere baksın?'],
  ask_where_plain: ['Which folders may be scanned?', 'Hangi klasörler taransın?'],
  ask_where_sub: ['Your Mac keeps some folders private. What GigaBelly cannot see is missing from the total.', 'Mac bazı klasörleri kapalı tutar. GigaBelly’nin göremediği yerler toplama girmez.'],
  ask_all: ['Everywhere', 'Her yere'],
  ask_all_sub: ['The most accurate result. Needs Full Disk Access.', 'En doğru sonuç. Tam Disk Erişimi ister.'],
  ask_some: ['Only where I say', 'Yalnızca seçtiklerime'],
  ask_some_sub: ['Choose the folders yourself. The rest is not scanned.', 'Klasörleri sen seç. Diğerleri taranmaz.'],
  ask_none: ['Scan without permission', 'İzin vermeden tara'],
  pieces: ['Which folders?', 'Hangi klasörler?'],
  pieces_sub: ['Your Mac may ask once for each of them.', 'Mac her biri için bir kez izin isteyebilir.'],
  pieces_go: ['Scan these', 'Bunları tara'],
  scan_all: ['Scan all of {a}', '{a} diskinin tamamı'],
  sort: ['Sort by', 'Sırala'],
  name: ['Name', 'Ad'],
  ok: ['Done', 'Tamam'],
  search: ['Search files and folders', 'Dosya veya klasör ara'],
  review_title: ['What would you like to remove?', 'Neler silinsin?'],
  review_next: ['Continue', 'Devam et'],
  review_sum: ['{a} selected', '{a} seçili'],
  plan_yes: ['Yes, move to trash', 'Evet, çöpe taşı'],
  m_view: ['View', 'Görünüm'],
  m_simple: ['Simple', 'Sade'],
  m_full: ['Every file', 'Tüm dosyalar'],
  m_rest: ['{n} small items', '{n} küçük öğe'],
  m_more: ['and {n} smaller items', 've {n} küçük öğe daha'],
  m_back: ['Back', 'Geri'],
  m_empty: ['This folder is empty.', 'Bu klasör boş.'],
  denied: ['{n} folders would not let me in, so the total may be low.', '{n} klasör beni içeri almadı, toplam eksik olabilir.'],
  gap_ask: ['{a} of the disk is in use. Why the difference?', 'Diskin {a} kadarı dolu. Aradaki fark ne?'],
  gap_found: ['Files in this scan', 'Bu taramadaki dosyalar'],
  gap_shared: ['Counted twice', 'İki kez sayılan'],
  gap_shared_sub: ['The system stores some copies only once, although each one shows its full size. Deleting one of them frees little or nothing.', 'Sistem bazı kopyaları diskte bir kez tutar ama her biri tam boyutuyla görünür. Birini silmek pek yer açmaz.'],
  gap_unseen: ['Not visible to the scan', 'Taramanın göremediği'],
  gap_unseen_sub: ['The system’s own area and its backups on this disk. Their separate sizes are not known.', 'Sistemin kendi alanı ve bu diskte tuttuğu yedekler. Ayrı ayrı boyutları bilinmiyor.'],
  gap_denied: ['Also {n} folders that would not let me in.', 'Bir de beni içeri almayan {n} klasör.'],
  gap_skipped: ['Also what you chose to leave out.', 'Bir de taramadan çıkardıkların.'],
  gap_outside: ['Outside of this scan', 'Bu taramanın dışında'],
  gap_unseen_home: ['Only your own files were scanned. The rest is apps, the system and anything else on the disk.', 'Yalnızca senin dosyaların tarandı. Geri kalanı uygulamalar, sistem ve diskteki diğer şeyler.'],
  gap_whole: ['Scan the whole disk', 'Tüm diski tara'],
  gap_spare: ['Cleared when needed', 'Gerekince boşalacak'],
  gap_spare_sub: ['The system counts this as free. It clears it by itself when space runs low.', 'Sistem burayı boş sayar. Yer azalınca kendisi temizler.'],
  gap_used: ['In use on the disk', 'Diskte dolu olan'],
  denied_fix: ['Grant Full Disk Access', 'Tam Disk Erişimi ver'],
  need_scan: ['Nothing scanned yet.', 'Henüz tarama yapılmadı.'],
  yet: ['Do not believe him. Let’s take a look.', 'Ona inanma. Bir bakalım.'],
  yet_sub: ['This page fills up after a scan.', 'Bu sayfa taramadan sonra dolar.'],
  yet_other: ['Scan somewhere else', 'Başka bir yeri tara'],
  yet_watch: ['Watch', 'İzle'],
  reveal: ['Show in folder', 'Klasörde göster'],
  spit: ['Move to trash', 'Çöpe taşı'],
  selected: ['{n} selected', '{n} seçili'],
  clear: ['Clear', 'Seçimi kaldır'],
  plan_ask: ['Move it to the trash?', 'Çöpe taşınsın mı?'],
  plan_none: ['Nothing here can be removed', 'Buradaki hiçbir şey silinemez'],
  plan_note: ['Nothing is erased yet. You can restore everything from the trash.', 'Henüz hiçbir şey silinmiyor. Hepsini çöpten geri alabilirsin.'],
  plan_cloud: ['This also disappears from your other devices', 'Diğer cihazlarından da silinir'],
  plan_cloud_sub: ['{n} of these are in {s}. In the trash here means gone from every device that uses the same account.', 'Bunların {n} tanesi {s} içinde. Buradan çöpe atınca aynı hesabı kullanan bütün cihazlardan gider.'],
  plan_cloud_one: ['This is in {s}. In the trash here means gone from every device that uses the same account.', 'Bu {s} içinde duruyor. Buradan çöpe atınca aynı hesabı kullanan bütün cihazlardan gider.'],
  plan_cloud_yes: ['Yes, from every device', 'Evet, bütün cihazlardan'],
  plan_private: ['Once the trash is emptied, this is gone for good', 'Çöp boşaltılınca bunun geri dönüşü yok'],
  private_browser: ['Browser profile', 'Tarayıcı profili'],
  private_browser_sub: ['Bookmarks, saved passwords and open sessions.', 'Yer imleri, kayıtlı parolalar ve açık oturumlar.'],
  private_passwords: ['Password manager', 'Parola yöneticisi'],
  private_passwords_sub: ['Your vault, maybe the only copy of it.', 'Parola kasan, belki de tek kopyası.'],
  private_wallet: ['Crypto wallet', 'Kripto cüzdanı'],
  private_wallet_sub: ['Without its keys nobody can get the money back.', 'Anahtarları olmadan parayı kimse geri getiremez.'],
  private_photos: ['Photo library', 'Fotoğraf arşivi'],
  private_photos_sub: ['Your photos, or all the edits you made to them.', 'Fotoğrafların ya da onlarda yaptığın bütün düzenlemeler.'],
  private_messages: ['Messages or mail', 'Mesajlar ya da postalar'],
  private_messages_sub: ['Conversations and attachments that may exist only on this computer.', 'Belki yalnızca bu bilgisayarda duran yazışmalar ve ekleri.'],
  private_notes: ['Notes, contacts or calendars', 'Notlar, kişiler ya da takvimler'],
  private_notes_sub: ['What is not in iCloud or another account is kept only here.', 'iCloud’da ya da başka bir hesapta olmayanlar yalnızca burada duruyor.'],
  plan_unsent: ['This work may exist only here', 'Bu çalışma yalnızca burada olabilir'],
  plan_unsent_sub: ['{p}: git has changes or commits that were not sent to a server.', '{p}: git’te sunucuya gönderilmemiş değişiklik ya da commit var.'],
  unsent_note: ['Work not sent', 'Gönderilmemiş çalışma'],
  plan_blocked: ['{n} left alone', '{n} öğeye dokunulmayacak'],
  done_quip: ['I was saving that for later.', 'Onu sonraya saklıyordum.'],
  haul: ['Off to the bin', 'Çöpe taşıyorum'],
  haul_plain: ['Moving to the trash', 'Çöpe taşınıyor'],
  haul_count: ['{n} of {m}', '{n} / {m}'],
  done_empty: ['Empty the trash and free the space', 'Çöpü boşalt ve yeri aç'],
  done_later: ['Leave it in the trash', 'Şimdilik çöpte kalsın'],
  done_flush: ['Now in the trash. The space comes back once you empty it.', 'Şu an çöpte. Çöpü boşaltınca yer açılır.'],
  done_failed: ['{a} stayed where it is', '{a} yerinde kaldı'],
  stuck: ['{a} cannot be moved right now', '{a} şu an taşınamıyor'],
  stuck_sub: ['Not counted above. Here is why:', 'Yukarıdaki toplama katılmadı. Sebebi:'],
  stuck_why: ['See why', 'Nedenine bak'],
  stuck_tried: ['It was tried, but it stayed where it is.', 'Denendi ama yerinde kaldı.'],
  try_again: ['Try again', 'Yeniden dene'],
  show_list: ['Show the list', 'Listeyi göster'],
  done_nothing: ['Nothing was moved', 'Hiçbir şey taşınmadı'],
  all_types: ['All types', 'Bütün türler'],
  dev_title: ['Developer leftovers', 'Yazılımcı artıkları'],
  dev_sub: ['node_modules, build output and package caches.', 'node_modules, derleme çıktıları ve paket önbellekleri.'],
  empty_list: ['Nothing here. Suspicious.', 'Burada bir şey yok. Şüpheli.'],
  empty_plain: ['Nothing found.', 'Bir şey bulunamadı.'],
  hunt: ['Find duplicates', 'Kopyaları bul'],
  hunt_min: ['Ignore files smaller than', 'Şundan küçük dosyaları atla:'],
  hunt_note: ['Only files that match byte for byte are listed. Apps and their data, software projects, hidden folders and system folders are skipped, because they need their copies.', 'Yalnızca baytı baytına aynı dosyalar listelenir. Uygulamalar ve verileri, yazılım projeleri, gizli klasörler ve sistem klasörleri atlanır, çünkü oradaki kopyalar gerekli.'],
  hunt_0: ['Lining up files by size', 'Dosyalar boyuta göre diziliyor'],
  hunt_1: ['Comparing first impressions', 'İlk izlenimler karşılaştırılıyor'],
  hunt_2: ['Reading them end to end', 'Baştan sona okunuyor'],
  hunt_none: ['No duplicates. Everyone here is an individual.', 'Kopya yok. Buradaki herkes bir birey.'],
  hunt_found: ['{a} wasted on copies', 'Kopyalara {a} gitmiş'],
  hunt_pick: ['Select the extra copies', 'Fazla kopyaları seç'],
  copies: ['{n} copies, {a} each', '{n} kopya, her biri {a}'],
  keeper: ['stays', 'kalsın'],
  safe: ['Safe to remove', 'Güvenle silinebilir'],
  careful: ['Check first', 'Önce bir bak'],
  info: ['For your information', 'Bilgin olsun'],
  safe_sub: ['The app that made these will make them again when needed.', 'Bunları oluşturan uygulama gerektiğinde yeniden oluşturur.'],
  careful_sub: ['Only you know whether you still need these.', 'Hâlâ gerekli mi, bunu yalnızca sen bilirsin.'],
  info_sub: ['Large, but must be cleaned with their own tool.', 'Büyükler ama kendi araçlarıyla temizlenmeliler.'],
  select_all_safe: ['Select everything safe', 'Güvenli olanların hepsini seç'],
  problem: ['Report a problem', 'Sorun bildir'],
  problem_copied: ['Copied, paste it there', 'Kopyalandı, oraya yapıştır'],
  problem_sub: ['Copies the version, your system and the last error codes, then opens GitHub. File names are never copied.', 'Sürümü, sistemini ve son hata kodlarını kopyalar, sonra GitHub’ı açar. Dosya adları kopyalanmaz.'],
  about: ['What is this?', 'Bu ne?'],
  about_owner: ['Belongs to', 'Kime ait?'],
  about_unknown: ['No idea. I swallowed it without chewing. If you don’t know it either, leave it.', 'Bilmiyorum, çiğnemeden yutmuşum. Sen de tanımıyorsan dokunma.'],
  about_unknown_plain: ['GigaBelly does not know this one. If you don’t know it either, leave it.', 'GigaBelly bunu tanımıyor. Sen de tanımıyorsan dokunma.'],
  about_inside: ['It is inside {a}', 'Şunun içinde: {a}'],
  about_locked: ['Cannot be removed here: {a}', 'Buradan silinemez: {a}'],
  about_ok: ['Got it', 'Anladım'],
  if_removed: ['If you remove it', 'Silersen ne olur?'],
  places: ['{n} places', '{n} yerde'],
  maybe_ate: ['Okay, maybe I ate a little.', 'Tamam, belki azıcık yemiş olabilirim.'],
  untouched: ['Not changed for', 'Şu süredir değişmemiş:'],
  years: ['{n} years', '{n} yıl'],
  year: ['1 year', '1 yıl'],
  weight_one: ['First weigh-in recorded. Scan the same place again to see a trend.', 'İlk tartı kaydedildi. Eğilimi görmek için aynı yeri yeniden tara.'],
  grown: ['Grew most since the previous scan:', 'Önceki taramadan beri en çok büyüyenler:'],
  room_title: ['How much space to free', 'Ne kadar yer açılsın'],
  room_all: ['Everything', 'Hepsi'],
  room_trash: ['{a} is already waiting in the trash. That space comes back once you empty it.', 'Çöpte zaten {a} bekliyor. Boşaltınca o yer geri gelir.'],
  trash_waits: ['{a} waiting in the trash', 'Çöpte {a} bekliyor'],
  trash_waits_sub: ['The space comes back once you empty it.', 'Boşaltınca o yer geri gelir.'],
  room_trash_go: ['Go to the trash', 'Çöpe git'],
  room_short: ['The safe things are not enough', 'Güvenle silinecekler yetmiyor'],
  room_none: ['Nothing here is safe to pick for you', 'Senin yerine seçebileceğim bir şey yok'],
  room_yours: ['Only you know whether you still need these.', 'Bunlara ihtiyacın var mı, onu ancak sen bilirsin.'],
  room_nothing: ['Nothing to suggest. Take a look at the biggest files instead.', 'Önerecek bir şey yok. En büyük dosyalara bir bak istersen.'],
  room_missing: ['{a} short', '{a} eksik'],
  mv_button: ['Move to another disk', 'Başka diske taşı'],
  mv_title: ['Where should {a} go?', '{a} nereye gitsin?'],
  mv_sub: ['It goes into a folder called GigaBelly on that disk.', 'O diskte GigaBelly adlı bir klasöre konur.'],
  mv_no_disk: ['No suitable disk. It has to be connected, writable and have free space. Network drives are left out.', 'Uygun disk yok. Takılı ve yazılabilir olmalı, üzerinde boş yer bulunmalı. Ağ diskleri sayılmaz.'],
  mv_ask: ['will move to {d}', '{d} diskine taşınacak'],
  mv_how: ['Everything is copied and compared first. Only then does the original go to the trash. Programs will not find it at its old place.', 'Önce kopyalanır, kopya aslıyla karşılaştırılır. Aslı ancak ondan sonra çöpe gider. Programlar onu eski yerinde bulamaz.'],
  mv_none: ['None of this can be moved', 'Bunların hiçbiri taşınamıyor'],
  mv_cloud: ['Synced with {s}. It will disappear from your other devices too.', '{s} ile eşitleniyor. Öteki cihazlarından da kalkar.'],
  mv_full: ['It needs {a}, but only {b} is free there.', '{a} gerekiyor, orada {b} boş yer var.'],
  mv_blocked: ['{n} will stay here', '{n} öğe yerinde kalıyor'],
  mv_yes: ['Move', 'Taşı'],
  mv_run: ['Carrying boxes', 'Koli taşınıyor'],
  mv_run_plain: ['Moving', 'Taşınıyor'],
  mv_keep_plugged: ['Keep the disk connected.', 'Diski çıkarma.'],
  mv_done: ['{a} is on {d} now', '{a} artık {d} diskinde'],
  mv_done_sub: ['The originals are in the trash. The space comes back once you empty it.', 'Asılları çöpte. Çöpü boşalttığında yer açılır.'],
  mv_stopped: ['Stopped', 'Durduruldu'],
  mv_failed: ['Nothing was moved', 'Hiçbir şey taşınmadı'],
  mv_safe: ['The originals are where they were.', 'Asılları yerinde duruyor.'],
  mv_show: ['Show it there', 'Yerini göster'],
  flush_all: ['Everything', 'Hepsi'],
  flush_ours: ['Only what I removed here', 'Yalnızca buradan attıklarım'],
  flush_ask_own: ['This erases everything in the trash for good. It cannot be undone.', 'Çöpteki her şey kalıcı olarak silinir. Geri alınamaz.'],
  log: ['History ({n})', 'Geçmiş ({n})'],
  log_trash: ['{n} in the trash', '{n} öğe çöpte'],
  log_moved: ['moved to {d}', '{d} diskine taşındı'],
  ours_ask: ['Erases for good the {a} you removed with GigaBelly. Anything else in the trash stays. This cannot be undone.', 'GigaBelly ile attığın {a} kalıcı olarak silinir. Çöpteki diğer şeyler kalır. Geri alınamaz.'],
  ours_done: ['{a} erased for good.', '{a} kalıcı olarak silindi.'],
  ours_left: ['{n} not erased', '{n} öğe silinmedi'],
  away_off: ['{d}, not connected', '{d}, bağlı değil'],
  away_show: ['Show', 'Göster'],
  weight_since: ['{a} since {d}', '{d} tarihinden beri {a}'],
  weight_all: ['All scans ({n})', 'Bütün taramalar ({n})'],
  weight_changes: ['Since the previous scan', 'Önceki taramadan beri'],
  weight_same: ['No large folder changed.', 'Büyük klasörlerin hiçbiri değişmedi.'],
  weight_date: ['Date', 'Tarih'],
  weight_size: ['Size', 'Boyut'],
  weight_files: ['Files', 'Dosya'],
  toilet_has: ['{a} waiting', '{a} bekliyor'],
  toilet_empty: ['Sparkling clean', 'Pırıl pırıl'],
  toilet_unknown: ['The system will not say how full it is', 'Sistem ne kadar dolu olduğunu söylemiyor'],
  toilet_unknown_sub: ['Grant Full Disk Access to see the size. You can empty it either way.', 'Boyutu görmek için Tam Disk Erişimi ver. Boşaltmak her durumda çalışır.'],
  toilet_look: ['Open the trash', 'Çöpü aç'],
  flush: ['Empty trash', 'Çöpü boşalt'],
  flush_ask: ['This erases everything in the trash for good, including things you put there yourself.', 'Çöpteki her şey kalıcı olarak silinir. Senin daha önce attıkların da dahil.'],
  flush_sure: ['Hey. Are you sure?', 'Bak, emin misin?'],
  flush_left: ['left, emptying', 'kaldı, boşaltılıyor'],
  flush_works: ['Emptying the trash', 'Çöp boşaltılıyor'],
  flush_wait: ['Working for {n} s. Many small files take a while, sometimes minutes.', '{n} saniyedir sürüyor. Çok sayıda küçük dosya varsa birkaç dakikayı bulabilir.'],
  flush_done: ['{a} erased for good', '{a} kalıcı olarak silindi'],
  flush_rest: ['{a} is still in the trash. Something may be using it.', 'Çöpte {a} kaldı. Bir uygulama kullanıyor olabilir.'],
  flush_go: ['Here we go!', 'Hadi bakalım!'],
  flush_yes: ['Yes, erase for good', 'Evet, kalıcı olarak sil'],
  report_intro: ['Folders, file types and the 100 largest files. Saved only where you choose.', 'Klasörler, dosya türleri ve en büyük 100 dosya. Yalnızca seçtiğin yere kaydedilir.'],
  report_html: ['For reading and printing', 'Okumak ve yazdırmak için'],
  report_csv: ['For Excel', 'Excel için'],
  report_json: ['For scripts and monitoring', 'Betikler ve izleme araçları için'],
  report_private: ['Hide my user name in paths', 'Yollarda kullanıcı adımı gizle'],
  report_saved: ['Saved.', 'Kaydedildi.'],
  report_cli: ['On servers, the belly command gives the same report without a window. It is a separate download on the release page:', 'Sunucularda belly komutu aynı raporu penceresiz verir. Sürüm sayfasından ayrıca indirilir:'],
  save: ['Save', 'Kaydet'],
  award: ['Achievement unlocked', 'Başarım açıldı'],
  secret: ['Secret', 'Gizli'],
  ag_clean: ['Cleaning', 'Temizlik'],
  ag_scan: ['Scanning', 'Tarama'],
  ag_dev: ['For developers', 'Yazılımcılara'],
  ag_dev_sub: ['Not part of the total.', 'Toplama dahil değil.'],
  ag_secret: ['Secret', 'Gizli'],
  awards_count: ['{n} of {m} unlocked', '{m} başarımdan {n} tanesi açık'],
  p_lang: ['Language', 'Dil'],
  p_theme: ['Theme', 'Tema'],
  p_jokes: ["Belly's comments", "Belly'nin yorumları"],
  p_jokes_sub: ['Excuses, denials and achievement pop-ups.', 'Bahaneler, inkârlar ve başarım bildirimleri.'],
  p_appetite: ['Scan speed', 'Tarama hızı'],
  p_appetite_sub: ['Gentle uses two threads. Full speed uses every core.', 'Nazik iki iş parçacığı kullanır. Tam hız bütün çekirdekleri.'],
  p_updates: ['Tell me about new versions', 'Yeni sürüm çıkınca haber ver'],
  p_updates_sub: ['Asks GitHub once a day for the latest version number. Nothing about you or your files is sent, and nothing is installed by itself.', 'Günde bir kez GitHub’a son sürüm numarasını sorar. Sana ya da dosyalarına dair bir şey göndermez, kendi kendine kurulum yapmaz.'],
  up_check: ['Check now', 'Şimdi bak'],
  up_none: ['This is the latest version.', 'En yeni sürüm bu.'],
  up_new: ['A new version is out', 'Yeni sürüm çıktı'],
  up_get: ['Update', 'Güncelle'],
  up_go: ['Update GigaBelly', 'GigaBelly’yi güncelle'],
  up_loading: ['Downloading {v}, {p}', '{v} indiriliyor, {p}'],
  up_wait: ['Waiting for the current job', 'Süren işin bitmesi bekleniyor'],
  up_install: ['Installing, will reopen', 'Kuruluyor, yeniden açılacak'],
  up_done: ['Updated to {v}', '{v} sürümüne güncellendi'],
  up_later: ['Later', 'Sonra'],
  w_update: ['GigaBelly {v} is out', 'GigaBelly {v} çıktı'],
  w_update_body: ['Open the app to update.', 'Güncellemek için uygulamayı aç.'],
  p_mascot: ['Mascot', 'Maskot'],
  auto: ['System', 'Sistem'],
  dark: ['Dark', 'Koyu'],
  light: ['Light', 'Açık'],
  on: ['On', 'Açık'],
  off: ['Off', 'Kapalı'],
  nibble: ['Gentle', 'Nazik'],
  normal: ['Normal', 'Normal'],
  feast: ['Full speed', 'Tam hız'],
  privacy: ['GigaBelly has no account and no telemetry. It goes online only to look for a new version, and to download it when you click Update. Your files and their names never leave this computer.', 'GigaBelly’de hesap ve telemetri yok. İnternete yalnızca yeni sürüme bakmak ve Güncelle’ye basarsan onu indirmek için çıkar. Dosyaların ve adları bu bilgisayardan çıkmaz.'],
  restart: ['Try again', 'Yeniden dene'],
  tagline: ['Your storage. His lunch.', 'Senin diskin. Onun öğle yemeği.'],
  checking: ['Taking another look', 'Bir daha bakılıyor'],
  checking_sub: ['The scan is not fresh, so the folders are checked again.', 'Tarama eskimiş, klasörler yeniden kontrol ediliyor.'],
  plan_changed: ['changed since the scan', 'taramadan sonra değişmiş'],
  scanned_at: ['Scanned {d}.', '{d} tarandı.'],
  refresh: ['Refresh', 'Yenile'],
  undo: ['Put it back', 'Geri al'],
  undone: ['Everything is back in its place', 'Hepsi yerine döndü'],
  undone_some: ['{n} items are back in their place', '{n} öğe yerine döndü'],
  undone_none: ['Nothing could be put back', 'Hiçbir şey geri alınamadı'],
  fake_name: ['Regular App', 'Normal Uygulama'],
  fake_age: ['I swear', 'yemin ederim'],
  fake_found: ['Um. Hello.', 'Şey… merhaba.'],
  snow_off: ['Stop the snow', 'Karı durdur'],
  snow_on: ['Let it snow', 'Kar yağsın'],
  show_skip: ['Skip', 'Geç'],
  show_hold: ['Hold to skip', 'Basılı tut'],
  undone_relief: ['Ah. So light.', 'Oh be, hafifledim.'],
  undone_quip: ['Fine. It was mine anyway.', 'İyi. Zaten benimdi.'],
  undone_failed: ['{n} items could not be put back', '{n} öğe geri alınamadı'],
  preview: ['Preview', 'Önizle'],
  copy_path: ['Copy path', 'Yolu kopyala'],
  pick: ['Select', 'Seç'],
  unpick: ['Deselect', 'Seçimi kaldır'],
  keep: ['Never touch this', 'Buna hiç dokunma'],
  skip: ['Leave out of scans', 'Taramalara katma'],
  key_space: ['Space', 'Boşluk'],
  kept: ['Hands off {n}.', '{n} artık güvende.'],
  kept_skip: ['{n} is left out from the next scan on.', '{n} bir sonraki taramadan itibaren atlanacak.'],
  undo_keep: ['Undo', 'Vazgeç'],
  f_filter: ['Filter', 'Filtre'],
  f_size: ['Size', 'Boyut'],
  f_age: ['Last changed', 'Son değişiklik'],
  f_kind: ['Type', 'Tür'],
  f_any: ['Any', 'Hepsi'],
  f_week: ['This week', 'Bu hafta'],
  f_month: ['This month', 'Bu ay'],
  f_year: ['Over a year ago', '1 yıldan eski'],
  f_years: ['Over 3 years ago', '3 yıldan eski'],
  c_exact: ['Identical', 'Birebir aynı'],
  c_looks: ['Look-alikes', 'Benzer fotoğraflar'],
  looks: ['Find look-alikes', 'Benzerleri bul'],
  looks_note: ['Finds photos that look alike: smaller copies, edits, shots taken a second apart. Photos inside a photo library or a software project are skipped. Nothing is selected for you.', 'Birbirine benzeyen fotoğrafları bulur: küçültülmüş kopyalar, düzenlenmiş hâller, peş peşe çekilenler. Fotoğraf arşivinin ve yazılım projelerinin içi atlanır. Hiçbiri senin yerine seçilmez.'],
  looks_unread: ['HEIC photos that could not be opened and compared: {n}', 'Açılamadığı için karşılaştırılamayan HEIC fotoğraf: {n}'],
  looks_busy: ['Looking at your photos', 'Fotoğraflarına bakıyor'],
  looks_none: ['No look-alikes. You really never took two?', 'Benzer yok. Hiç mi iki kere çekmedin?'],
  looks_found: ['{n} groups of look-alikes', '{n} grup benzer fotoğraf'],
  looks_group: ['{n} photos', '{n} fotoğraf'],
  looks_pick: ['Select all but the largest', 'En büyüğü dışındakileri seç'],
  largest: ['largest', 'en büyük'],
  snapshots: ['Time Machine keeps {n} local copies on this disk', 'Time Machine bu diskte {n} yerel kopya tutuyor'],
  snapshots_sub: ['macOS removes them by itself when space runs low, and does not say how big they are.', 'Yer azalınca macOS bunları kendisi siler. Ne kadar yer tuttuklarını söylemiyor.'],
  a_measuring: ['Measuring, {n} of {m}', 'Ölçülüyor, {n}/{m}'],
  a_total: ['{n} apps, {a} in total', '{n} uygulama, toplam {a}'],
  a_find: ['Find an app', 'Uygulama ara'],
  a_week: ['opened this week', 'bu hafta açıldı'],
  a_month: ['opened this month', 'bu ay açıldı'],
  a_months: ['unopened for {n} mo', '{n} aydır açılmadı'],
  a_years: ['unopened for {n} yr', '{n} yıldır açılmadı'],
  a_docs: ['may hold documents', 'belgelerin de olabilir'],
  a_guess: ['only the name matches', 'yalnızca adı tutuyor'],
  a_used: ['last opened {d}', 'son açılış {d}'],
  a_unknown: ['last opened: unknown', 'son açılış bilinmiyor'],
  a_sort_used: ['Unused', 'Kullanılmayan'],
  a_remove: ['Remove {a}', '{a} kaldır'],
  a_admin: ['Only an administrator can remove this one. Show it in Finder and drag it to the trash there.', 'Bunu yalnızca yönetici kaldırabilir. Finder’da gösterip oradan çöpe sürükle.'],
  a_orphans: ['Left behind', 'Sahipsiz kalanlar'],
  a_orphans_sub: ['Nothing from their makers is installed any more, and nothing has touched them for a month. If you keep an app on another disk, leave its things here.', 'Bunları bırakanların kurulu uygulaması yok, bir aydır da dokunan olmamış. Uygulamayı başka bir diskte tutuyorsan bırak kalsın.'],
  a_app: ['The app itself', 'Uygulamanın kendisi'],
  a_cache: ['Cache', 'Önbellek'],
  a_logs: ['Logs', 'Günlükler'],
  a_state: ['Window positions', 'Pencere durumu'],
  a_dataset: ['Settings and data', 'Ayarlar ve veriler'],
  a_agent: ['Starts at login', 'Açılışta başlayan parça'],
  a_nosize: ['size unknown', 'boyutu bilinmiyor'],
  a_orphans_sub_win: ['Programs you removed left these. If you plan to install one again, leave its things here.', 'Kaldırdığın programlardan kaldı. Birini yeniden kuracaksan eşyası dursun.'],
  a_store: ['Apps from the Microsoft Store are not listed here.', 'Microsoft Store uygulamaları burada görünmez.'],
  s_note: ['from {s}', '{s} üzerinden'],
  s_ask: ['{s} installed this, so {s} has to remove it. I will open {s} and wait here.', 'Bunu {s} kurmuş, kaldırması gereken de o. Ben {s} uygulamasını açıp burada beklerim.'],
  s_warn: ['Its files ({a}) do not go to the trash, so I cannot bring them back. Saved games inside its folder may go too.', 'Dosyaları ({a}) çöpe gitmez, yani geri getiremem. Klasörünün içindeki oyun kayıtları da gidebilir.'],
  s_start: ['Open {s}', '{s} uygulamasını aç'],
  s_wait: ['Waiting for {s}', '{s} bekleniyor'],
  s_wait_sub: ['Confirm there if it asks. If it only opened, find {n} in your library and uninstall it. You can also close this.', 'Sorarsa orada onayla. Yalnızca açıldıysa kütüphanende {n} öğesini bulup kaldır. Burayı kapatabilirsin de.'],
  s_again: ['Open {s} again', '{s} uygulamasını yeniden aç'],
  s_left: ['Gone, but its shortcut is still here.', 'Gitti ama kısayolu duruyor.'],
  refill: ['Last cleaned {d}. {a} is back.', 'Son temizlik: {d}. {a} geri geldi.'],
  u_version: ['version {v}', 'sürüm {v}'],
  u_ask: ['This opens the program’s own uninstaller. Follow its steps. I will wait here and then show you what it left behind.', 'Programın kendi kaldırıcısı açılır. Adımlarını izle. Ben burada beklerim, sonra geride ne bıraktığını gösteririm.'],
  u_start: ['Open the uninstaller', 'Kaldırıcıyı aç'],
  u_retry: ['Try again', 'Yeniden dene'],
  u_settings: ['Open Windows Settings', 'Windows Ayarları’nı aç'],
  u_declined: ['Windows asked for permission and the answer was no. Nothing was removed.', 'Windows izin istedi, izin verilmedi. Hiçbir şey kaldırılmadı.'],
  u_wait: ['It is packing its bags', 'Eşyalarını topluyor'],
  u_wait_plain: ['Waiting for the uninstaller', 'Kaldırıcı bekleniyor'],
  u_wait_sub: ['Follow the steps in its own window. You can also close this, the uninstaller keeps going.', 'Kendi penceresindeki adımları izle. Burayı kapatsan da kaldırıcı devam eder.'],
  u_still: ['It is still installed', 'Hâlâ kurulu'],
  u_wait_returned: ['If its uninstaller is still open, finish it there and I will notice. If you cancelled it, you can close this.', 'Kaldırıcısı hâlâ açıksa oradan bitir, ben fark ederim. Vazgeçtiysen burayı kapatabilirsin.'],
  u_again: ['Open the uninstaller again', 'Kaldırıcıyı yeniden aç'],
  u_leave: ['Close', 'Kapat'],
  u_gone: ['{n} is gone', '{n} kaldırıldı'],
  u_clean: ['I found nothing it left behind.', 'Geride bıraktığı bir şey bulamadım.'],
  u_left: ['Gone, but it left these behind. Only the names match, so tick what may go.', 'Gitti ama bunları bıraktı. Yalnızca adları tutuyor, gidecekleri sen işaretle.'],
  u_leave_rest: ['Leave them', 'Kalsınlar'],
  drop: ['Drop it. Let me have a taste.', 'Bırak, bir tadına bakayım.'],
  drop_plain: ['Drop the folder to scan it', 'Taramak için klasörü bırak'],
  p_watch: ['Keep an eye on the disk', 'Diske göz kulak ol'],
  p_watch_sub: ['Stays in the menu bar after you close the window, tells you when space runs low, and starts with the computer.', 'Pencereyi kapatınca menü çubuğunda kalır, yer azalınca haber verir, bilgisayarla birlikte açılır.'],
  p_watch_sub_win: ['Stays next to the clock after you close the window, tells you when space runs low, and starts with the computer.', 'Pencereyi kapatınca saatin yanında kalır, yer azalınca haber verir, bilgisayarla birlikte açılır.'],
  p_every: ['Scan by itself', 'Kendi kendine tarasın'],
  p_every_sub: ['The place you scanned last. Only while the window is closed, and not on battery.', 'En son taradığın yeri. Yalnızca pencere kapalıyken, pildeyken değil.'],
  p_alert: ['Tell me when the disk is', 'Disk şu kadar dolunca haber ver'],
  never: ['Never', 'Hiç'],
  day: ['Every day', 'Her gün'],
  week: ['Every week', 'Her hafta'],
  p_keep: ['Hands off', 'Dokunulmayacaklar'],
  p_keep_sub: ['Never suggested and never removed. Right-click any file or folder to add it.', 'Önerilmez, silinmez. Eklemek için bir dosyaya ya da klasöre sağ tıkla.'],
  p_keep_lost: ['The list could not be read and is empty now. Add what matters again. Until you confirm, nothing can be removed.', 'Liste okunamadı, şu an boş. Önemli olanları yeniden ekle. Sen onaylayana kadar hiçbir şey silinemez.'],
  p_keep_seen: ['I have checked, carry on', 'Baktım, devam et'],
  p_keep_skip: ['not scanned either', 'taranmıyor da'],
  remove: ['Remove from the list', 'Listeden çıkar'],
  g_free: ['free', 'boş'],
  g_read: ['looked at', 'tarandı'],
  g_full: ['{p} full', '{p} dolu'],
  g_scanned: ['scanned {d}', '{d} tarandı'],
  g_never: ['nothing scanned yet', 'henüz taranmadı'],
  g_reading: ['Belly is looking around', 'Belly etrafa bakıyor'],
  g_reading_plain: ['Scanning', 'Taranıyor'],
  g_spare: ['{a} can go right away', '{a} hemen açılabilir'],
  g_look: ['Review', 'Göz at'],
  g_more: ['Since the previous scan', 'Önceki taramadan beri'],
  g_again: ['Scan', 'Tara'],
  g_stop: ['Stop', 'Durdur'],
  g_apps: ['Apps', 'Uygulama'],
  g_trash: ['Trash', 'Çöp'],
  g_bin: ['Bin', 'Çöp'],
  g_open: ['Open', 'Aç'],
  w_full_more: ['About {a} can go right away.', 'Yaklaşık {a} hemen açılabilir.'],
  w_full_trash: ['{a} is waiting in the trash.', 'Çöpte {a} bekliyor.'],
  w_scan: ['Scan with GigaBelly', 'GigaBelly ile tara'],
  w_open: ['Open GigaBelly', 'GigaBelly’yi aç'],
  w_quit: ['Quit', 'Çık'],
  w_leave: ['My mouth is still full', 'Ağzım hâlâ dolu'],
  w_leave_plain: ['GigaBelly is still working', 'GigaBelly hâlâ çalışıyor'],
  w_leave_body: ['If you quit now, it stops after the current item. The rest stays where it is.', 'Şimdi çıkarsan sıradaki öğe bitince durur. Kalanlar yerinde kalır.'],
  w_leave_yes: ['Stop and quit', 'Durdur ve çık'],
  w_leave_no: ['Keep going', 'Devam et'],
  w_percent: ['{p}%', '%{p}'],
  w_full: ['Your disk is {p}% full', 'Diskin %{p} dolu'],
  w_full_other: ['{n} is {p}% full', '{n} %{p} dolu'],
  w_full_body: ['{a} is still free. Belly swears it was not him.', '{a} boş yer kaldı. Belly “ben yemedim” diyor.'],
  w_full_plain: ['{a} is still free.', '{a} boş yer kaldı.'],
  w_grew: ['Belly has grown', 'Belly kilo almış'],
  w_grew_plain: ['Your disk is filling up', 'Diskin doluyor'],
  w_grew_most: ['Mostly {n}: {a}.', 'En çok {n}: {a}.'],
  w_jump_body: ['{a} more since yesterday. A scan shows where it went.', 'Dünden beri {a} arttı. Nereye gittiğini tarayınca görürsün.'],
  w_grew_body: ['{a} more than at the previous scan.', 'Önceki taramadan beri {a} arttı.'],
  spat_total: ['{a} spat out so far', 'Şimdiye kadar {a} tükürdü'],
} as const satisfies Record<string, Pair>;

export type Key = keyof typeof S;
const pick = (p: Pair) => p[lang() === 'tr' ? 1 : 0];

export function t(key: Key, vars: Record<string, string | number> = {}): string {
  return pick(S[key]).replace(/\{(\w+)\}/g, (_, k: string) => String(vars[k] ?? ''));
}
/** The string with its placeholders unfilled, for callers that fill them elsewhere. */
export function raw(key: Key): string {
  return pick(S[key]);
}
/** When the disk will be full at the usual pace, or an empty string if that is far off or unknown. */
export function forecast(points: Point[], free: number): string {
  const left = daysLeft(points, free);
  if (left < 60) return t('forecast_d', { n: Math.max(1, Math.round(left)) });
  return left < 730 ? t('forecast_m', { n: Math.round(left / 30) }) : '';
}
/** Joke text when jokes are on, plain text otherwise. */
export const tj = (joke: Key, plain: Key) => t(jokes() ? joke : plain);
export const pageName = (v: View) => pick(PAGES[v][0]);
export const pageNote = (v: View) => pick(PAGES[v][1]);
export const sectionName = (s: Section) => pick(SECTION_NAMES[s] ?? PAGES[s][0]);

/** For example "Room for about 40,000 photos or 30 hours of video". Empty for small amounts. */
export function worthLine(size: number) {
  const [a, b] = worth(size).map((w) => t(`worth_${w.unit}`, { n: count(w.n) }));
  return a && b ? t('worth', { a, b }) : '';
}

const PIECES: Record<string, Pair> = {
  Desktop: ['Desktop', 'Masaüstü'], Documents: ['Documents', 'Belgeler'], Downloads: ['Downloads', 'İndirilenler'],
  Pictures: ['Pictures', 'Resimler'], Movies: ['Movies', 'Filmler'], Videos: ['Videos', 'Videolar'], Music: ['Music', 'Müzik'],
  Library: ['App data (Library)', 'Uygulama verileri (Library)'], '*': ['All other folders', 'Diğer bütün klasörler'],
};
export const pieceName = (p: string) => (PIECES[p] ? pick(PIECES[p]) : p);

const KINDS: Record<Kind, Pair> = {
  media: ['Video and audio', 'Video ve ses'], code: ['Code and models', 'Kod ve modeller'],
  archive: ['Archives and installers', 'Arşiv ve kurulum'], doc: ['Documents and data', 'Belge ve veri'],
  app: ['App files', 'Uygulama dosyaları'], image: ['Images', 'Görseller'],
  other: ['Everything else', 'Geri kalan'], folder: ['Folders', 'Klasörler'],
};
export const kindName = (k: Kind) => pick(KINDS[k]);

const REFUSALS: Record<Refusal, Pair> = {
  system: ['Part of the operating system', 'İşletim sisteminin parçası'],
  in_trash: ['Already in the trash', 'Zaten çöpte'],
  essential: ['Other things depend on this folder', 'Bu klasöre başka şeyler bağlı'],
  secrets: ['Contains keys or passwords', 'Anahtar ya da parola içerir'],
  inside_package: ['Part of an app, library, virtual machine or backup, remove the whole thing instead', 'Bir uygulamanın, arşivin, sanal makinenin ya da yedeğin parçası, silinecekse bütünü silinmeli'],
  changed: ['Changed since the scan', 'Taramadan sonra değişmiş'],
  gone: ['No longer there', 'Artık yerinde değil'],
  last_copy: ['The last remaining copy', 'Kalan son kopya'],
  kept: ['On your hands-off list', 'Dokunulmayacaklar listende'],
  running: ['Running right now, quit it first', 'Şu an çalışıyor, önce kapat'],
  admin: ['Only an administrator can remove it', 'Yalnızca yönetici kaldırabilir'],
  no_remove: ['Its maker or your administrator does not allow removing it', 'Yapımcısı ya da yöneticin kaldırılmasına izin vermiyor'],
  fixed: ['Programs look for it at this place', 'Programlar onu burada arıyor'],
  too_big: ['Too big for the file system of that disk', 'O diskin biçimi için fazla büyük'],
  no_copy: ['Only in the cloud, locked or not copyable', 'Yalnızca bulutta, kilitli ya da kopyalanamıyor'],
  not_ours: ['The scanned folder itself, or another disk', 'Taranan klasörün kendisi ya da başka bir disk'],
};
export const refusal = (r: Refusal) => pick(REFUSALS[r]);
/** The engine reports a refusal during execution by its Rust name. */
export const failure = (e: string) => {
  const k = e.replace(/(?!^)([A-Z])/g, '_$1').toLowerCase();
  return k in REFUSALS ? refusal(k as Refusal) : brief(e);
};

interface Rule {
  name: Pair;
  /** What it is, for someone who has never heard of it. */
  what: Pair;
  /** What happens if it is removed, or how to remove it with its own tool. */
  after: Pair;
  joke?: Pair;
}
export const RULES: Record<string, Rule> = {
  node_modules: {
    name: ['node_modules', 'node_modules'],
    what: ['Ready-made code your projects downloaded.', 'Projelerinin internetten indirdiği hazır kodlar.'],
    after: ['The project does not run until you type npm install in its folder. That downloads them again.', 'Klasöründe npm install yazana kadar proje çalışmaz. O komut hepsini yeniden indirir.'],
    joke: ['Heavier than a black hole.', 'Kara delikten ağır.'],
  },
  recent_projects: {
    name: ['Projects you are working on', 'Üzerinde çalıştığın projeler'],
    what: ['Downloaded or generated files of projects changed in the last two weeks.', 'Son iki haftada değişen projelerin indirilmiş ya da üretilmiş dosyaları.'],
    after: ['Your own code stays, but you have to install and build again before you can go on.', 'Kendi kodun kalır ama devam etmeden önce yeniden kurup derlemen gerekir.'],
  },
  build_output: {
    name: ['Build output', 'Derleme çıktıları'],
    what: ['Files made from your code when you build or run a project.', 'Projeyi derlerken ya da çalıştırırken kodundan üretilen dosyalar.'],
    after: ['Your code stays. The next build makes them again and takes longer.', 'Kodun kalır. Sonraki derleme bunları yeniden üretir, o yüzden uzun sürer.'],
    joke: ['Yesterday’s builds, still warm.', 'Dünkü derlemeler, hâlâ ılık.'],
  },
  cmake_build: {
    name: ['CMake build folders', 'CMake derleme klasörleri'],
    what: ['Files CMake made when a project was built.', 'CMake’in bir projeyi derlerken ürettiği dosyalar.'],
    after: ['Your code stays. Options you chose when you set up the build are lost, so note them down first.', 'Kodun kalır. Derlemeyi kurarken seçtiğin ayarlar gider, önce onları not et.'],
  },
  test_browsers: {
    name: ['Browsers for testing', 'Test tarayıcıları'],
    what: ['Browsers that Playwright, Puppeteer or Cypress downloaded to test websites.', 'Playwright, Puppeteer ya da Cypress’in site denemek için indirdiği tarayıcılar.'],
    after: ['Your tests fail until you install them again, for example with: npx playwright install', 'Yeniden kurana kadar testlerin çalışmaz. Örneğin şu komutla kurulur: npx playwright install'],
  },
  pods: {
    name: ['CocoaPods', 'CocoaPods'],
    what: ['Libraries your iPhone and Mac projects downloaded.', 'iPhone ve Mac projelerinin indirdiği kütüphaneler.'],
    after: ['The project does not build until you type pod install in its folder.', 'Klasöründe pod install yazana kadar proje derlenmez.'],
  },
  venv: {
    name: ['Python environments', 'Python ortamları'],
    what: ['A separate Python for one project, with the packages it needs.', 'Tek bir projeye özel Python ve ihtiyaç duyduğu paketler.'],
    after: ['You have to set it up again. Without a list such as requirements.txt you may not remember what was in it.', 'Yeniden kurman gerekir. requirements.txt gibi bir liste yoksa içinde ne olduğunu hatırlamayabilirsin.'],
  },
  ide_history: {
    name: ['Code editor caches with local history', 'Yerel geçmişi olan kod düzenleyici önbellekleri'],
    what: ['The index of an editor such as IntelliJ, PyCharm or Android Studio, together with its local history.', 'IntelliJ, PyCharm, Android Studio gibi bir düzenleyicinin dizini ve yanında tuttuğu yerel geçmiş.'],
    after: ['The index is made again. The local history is not: older versions of files you never committed are lost.', 'Dizin yeniden oluşur ama yerel geçmiş geri gelmez. Commit etmediğin dosyaların eski halleri kaybolur.'],
  },
  terraform: {
    name: ['Terraform folders', 'Terraform klasörleri'],
    what: ['Plugins and settings Terraform keeps next to a project.', 'Terraform’un proje yanında tuttuğu eklentiler ve ayarlar.'],
    after: ['terraform init downloads the plugins again. Settings kept only here, such as the chosen workspace, are lost.', 'terraform init eklentileri yeniden indirir. Seçili çalışma alanı gibi yalnızca burada duran ayarlar gider.'],
  },
  pkg_cache: {
    name: ['Package manager caches', 'Paket yöneticisi önbellekleri'],
    what: ['Copies of packages that tools like npm, pip or Cargo downloaded before.', 'npm, pip, Cargo gibi araçların daha önce indirdiği paketlerin kopyaları.'],
    after: ['They are downloaded again when a project needs them. You need internet for that.', 'Bir projeye gerektiğinde yeniden indirilir. Bunun için internet gerekir.'],
    joke: ['Every version of everything, just in case.', 'Her şeyin her sürümü, lazım olur diye.'],
  },
  pnpm_store: {
    name: ['pnpm store', 'pnpm deposu'],
    what: ['Packages pnpm shares between your projects.', 'pnpm’in projelerin arasında paylaştırdığı paketler.'],
    after: ['Deleting it frees little, because your projects use the same files. To remove only what is unused, run: pnpm store prune', 'Silmek az yer açar, çünkü projelerin aynı dosyaları kullanıyor. Yalnızca kullanılmayanları silmek için çalıştır: pnpm store prune'],
  },
  conda_pkgs: {
    name: ['Conda packages', 'Conda paketleri'],
    what: ['Packages conda downloaded and shares between your environments.', 'Conda’nın indirdiği ve ortamların arasında paylaştırdığı paketler.'],
    after: ['Deleting them by hand can free little, because your environments use the same files. To remove only what is unused, run: conda clean --all', 'Elle silmek az yer açabilir, çünkü ortamların aynı dosyaları kullanıyor. Yalnızca kullanılmayanları silmek için çalıştır: conda clean --all'],
  },
  rust_toolchains: {
    name: ['Rust toolchains', 'Rust araç zincirleri'],
    what: ['The versions of the Rust compiler you installed with rustup.', 'rustup ile kurduğun Rust derleyicisi sürümleri.'],
    after: ['Projects that need a removed version do not build until you install it again. To see them, run: rustup toolchain list. To remove one: rustup toolchain uninstall, followed by its name', 'Silinen sürümü kullanan projeler, onu yeniden kurana kadar derlenmez. Görmek için çalıştır: rustup toolchain list. Birini silmek için: rustup toolchain uninstall ve sürümün adı'],
  },
  maven: {
    name: ['Maven repository', 'Maven deposu'],
    what: ['Java libraries your projects downloaded.', 'Java projelerinin indirdiği kütüphaneler.'],
    after: ['Most are downloaded again. Packages you installed by hand do not come back.', 'Çoğu yeniden indirilir. Elle kurduğun paketler geri gelmez.'],
  },
  xcode_derived: {
    name: ['Xcode DerivedData', 'Xcode DerivedData'],
    what: ['Files Xcode makes while it builds your apps.', 'Xcode’un uygulamalarını derlerken ürettiği dosyalar.'],
    after: ['Your projects stay. Xcode makes them again, so the next build takes longer.', 'Projelerin kalır. Xcode bunları yeniden üretir, o yüzden sonraki derleme uzun sürer.'],
    joke: ['Have you tried deleting DerivedData? Yes. Everyone has.', 'DerivedData’yı silmeyi denedin mi? Evet. Herkes denedi.'],
  },
  xcode_devices: {
    name: ['Xcode device support', 'Xcode cihaz desteği'],
    what: ['Files Xcode copied from each iPhone, Watch or Apple TV you connected.', 'Xcode’un bağladığın her iPhone, Watch ve Apple TV’den kopyaladığı dosyalar.'],
    after: ['Xcode copies them again when you connect the device. Crash reports from system versions you no longer have get harder to read.', 'Cihazı bağlayınca Xcode yeniden kopyalar. Artık sende olmayan sistem sürümlerinin çökme raporlarını okumak zorlaşır.'],
  },
  xcode_archives: {
    name: ['Xcode archives', 'Xcode arşivleri'],
    what: ['The versions of your apps you packed for release.', 'Uygulamalarının yayınlamak için paketlediğin sürümleri.'],
    after: ['They do not come back. Without them you cannot read crash reports of those versions.', 'Geri gelmezler. Bunlar olmadan o sürümlerin çökme raporlarını okuyamazsın.'],
  },
  simulators: {
    name: ['iOS simulators', 'iOS simülatörleri'],
    what: ['Pretend iPhones and iPads that Xcode runs on your Mac.', 'Xcode’un Mac’inde çalıştırdığı sanal iPhone ve iPad’ler.'],
    after: ['Remove them with Xcode’s own tool. For those that no longer work, run: xcrun simctl delete unavailable', 'Xcode’un kendi aracıyla silinmeli. Artık çalışmayanlar için çalıştır: xcrun simctl delete unavailable'],
  },
  docker: {
    name: ['Docker', 'Docker'],
    what: ['The virtual disk where Docker keeps its images, containers and data.', 'Docker’ın imajlarını, konteynerlerini ve verilerini tuttuğu sanal disk.'],
    after: ['Deleting it would erase your databases in there too. To remove what is unused, run: docker system prune', 'Silinirse içindeki veritabanların da gider. Kullanılmayanları silmek için çalıştır: docker system prune'],
  },
  android_avd: {
    name: ['Android emulators', 'Android emülatörleri'],
    what: ['Pretend Android phones for testing apps.', 'Uygulama denemek için kullanılan sanal Android telefonlar.'],
    after: ['The devices are gone, with the apps and data inside. You can create new, empty ones.', 'Cihazlar içlerindeki uygulama ve verilerle birlikte gider. Yeni ve boş olanlarını oluşturabilirsin.'],
  },
  ai_models: {
    name: ['Local AI models', 'Yerel yapay zekâ modelleri'],
    what: ['Models that apps like Ollama or LM Studio downloaded to run on your computer.', 'Ollama, LM Studio gibi uygulamaların bilgisayarında çalıştırmak için indirdiği modeller.'],
    after: ['The model stops working until you download it again, which can take long. Models you made yourself do not come back.', 'Yeniden indirene kadar model çalışmaz, indirmesi uzun sürebilir. Kendi yaptığın modeller geri gelmez.'],
  },
  app_cache: {
    name: ['App caches', 'Uygulama önbellekleri'],
    what: ['Copies apps keep so they open faster, such as pictures they already loaded.', 'Uygulamaların hızlı açılmak için sakladığı kopyalar. Daha önce yüklenen görseller gibi.'],
    after: ['Your documents and accounts stay. Apps may be slower the first time while they load things again. Quit them first.', 'Belgelerin ve hesapların kalır. Uygulamalar ilk açılışta biraz yavaş olabilir, çünkü bunları yeniden yükler. Önce uygulamaları kapat.'],
    joke: ['Just crumbs, I swear.', 'Kırıntı onlar, yemin ederim.'],
  },
  logs: {
    name: ['Logs and crash dumps', 'Günlükler ve çökme kayıtları'],
    what: ['Notes apps write about what they did and why they crashed.', 'Uygulamaların ne yaptığına ve neden çöktüğüne dair tuttuğu notlar.'],
    after: ['Apps keep working as before. You only miss them if you are looking into a problem right now.', 'Uygulamalar aynen çalışır. Yalnızca şu an bir sorunu araştırıyorsan lazım olur.'],
    joke: ['Nobody has ever read these.', 'Bunları bugüne kadar kimse okumadı.'],
  },
  temp: {
    name: ['Temporary files', 'Geçici dosyalar'],
    what: ['Files programs needed for a moment and did not clean up.', 'Programların bir anlığına kullanıp arkasında bıraktığı dosyalar.'],
    after: ['Usually nothing changes. Files from the last two days are left out, because they may still be in use.', 'Genelde hiçbir şey değişmez. Son iki günün dosyaları hâlâ kullanılıyor olabilir diye listede yok.'],
    joke: ['Temporary since 2019.', '2019’dan beri geçici.'],
  },
  installers: {
    name: ['Old installers', 'Eski kurulum dosyaları'],
    what: ['Files in Downloads that you use to install an app or a system.', 'İndirilenler’de duran, uygulama ya da sistem kurmaya yarayan dosyalar.'],
    after: ['Apps you already installed keep working. To install again, you have to download the file again.', 'Kurduğun uygulamalar çalışmaya devam eder. Yeniden kurmak istersen dosyayı tekrar indirmen gerekir.'],
    joke: ['Used once, kept forever.', 'Bir kez kullanıldı, sonsuza dek saklandı.'],
  },
  phone_backup: {
    name: ['iPhone backups', 'iPhone yedekleri'],
    what: ['Copies of your iPhone or iPad saved on this computer.', 'iPhone’unun ya da iPad’inin bu bilgisayara alınmış yedekleri.'],
    after: ['You can no longer restore the device from this backup. If you have no other, keep it.', 'Cihazını bu yedekten geri yükleyemezsin. Başka yedeğin yoksa silme.'],
  },
  hibernate: {
    name: ['Hibernation file', 'Hazırda bekletme dosyası'],
    what: ['Windows saves your open work here when the computer hibernates.', 'Bilgisayar hazırda bekletilirken Windows açık işlerini buraya kaydeder.'],
    after: ['To remove it, turn hibernation off. That also turns off fast startup. Run as admin: powercfg /h off', 'Silmek için hazırda bekletmeyi kapatman gerekir. Hızlı başlatma da kapanır. Yönetici olarak çalıştır: powercfg /h off'],
  },
  windows_old: {
    name: ['Previous Windows', 'Önceki Windows'],
    what: ['The Windows you had before the last big update.', 'Son büyük güncellemeden önceki Windows’un.'],
    after: ['Without it you cannot go back to that version. Remove it with Disk Cleanup.', 'Silersen o sürüme geri dönemezsin. Disk Temizleme ile kaldır.'],
  },
  win_update: {
    name: ['Windows Update files', 'Windows Update dosyaları'],
    what: ['Updates Windows has downloaded.', 'Windows’un indirdiği güncellemeler.'],
    after: ['Windows downloads again what it still needs. Remove them with Disk Cleanup.', 'Windows hâlâ gerekenleri yeniden indirir. Disk Temizleme ile kaldır.'],
  },
};
export const ruleText = (r: string) => {
  const x = RULES[r];
  return x ? { name: pick(x.name), what: pick(x.what), after: pick(x.after), joke: x.joke && pick(x.joke) } : { name: r, what: '', after: '', joke: undefined };
};

export const aboutText = (k: Known) => ('rule' in k ? ruleText(k.rule) : { what: pick(k.what), after: pick(k.after) });

const MOODS: [number, Pair][] = [
  [100, ['Worth it.', 'Değdi.']],
  [99, ["Don't look at me.", 'Bana bakma.']],
  [95, ['We need a bigger disk.', 'Bize daha büyük disk lazım.']],
  [85, ['It was like that when I got here.', 'Ben geldiğimde böyleydi.']],
  [70, ['Okay, hear me out.', 'Tamam, bi’ dinle.']],
  [50, ['I can explain.', 'Açıklayabilirim.']],
  [30, ['Just a little snack.', 'Ufak bir atıştırmalık sadece.']],
  [0, ["I'm literally starving.", 'Açlıktan ölüyorum resmen.']],
];
export function moodLine(full: number) {
  // Rounds down so that 99.7% does not count as 100%.
  const pct = Math.floor(full * 100);
  return pick((MOODS.find(([min]) => pct >= min) ?? MOODS[MOODS.length - 1]!)[1]);
}
const POKES: Pair[] = [
  ['Hey.', 'Hop.'], ['That tickles.', 'Gıdıklanıyorum.'], ['There is data in there!', 'Orada veri var!'],
  ['Personal space, please.', 'Kişisel alan, lütfen.'], ['I will tell your SSD.', 'SSD’ne söylerim.'],
  ['Who was that?', 'Kimdi o?'], ['I am working here.', 'Çalışıyoruz şurada.'], ['Not the hat.', 'Bereye dokunma.'],
];
let lastPoke = -1;
/** Never the same line twice in a row. */
export function pokeLine(n: number) {
  if (n >= 10) return pick(['Stop poking my belly.', 'Göbeğimi dürtme artık.']);
  const others = POKES.map((_, i) => i).filter((i) => i !== lastPoke);
  lastPoke = others[Math.floor(Math.random() * others.length)]!;
  return pick(POKES[lastPoke]!);
}

const WHIMS: Partial<Record<Mood, Pair>> = {
  eager: ['Go on. I could use the room.', 'Hadi, biraz hafifleyelim.'],
  letdown: ['Oh. Never mind, then.', 'Hı. Peki, olsun.'],
  blinded: ['Who turned off the lights?', 'Işıkları kim kapattı?'],
  aloof: ['I was not even trying.', 'Denemedim ki zaten.'],
  dozing: ['Zzz.', 'Hrrr…'],
  woken: ['I was not asleep.', 'Uyumuyordum.'],
  countdown: ['Here it comes, here it comes…', 'Geliyor, geliyor…'],
  newyear: ['Happy New Year!', 'Mutlu yıllar!'],
  caught: ['I was only looking at it.', 'Sadece bakıyordum.'],
};
const DANGLES: Partial<Record<string, readonly Pair[]>> = {
  hang: [
    ['You scrolled off, so I came along.', 'Sen inince ben de geldim.'], ['So this is where you hang out.', 'Demek burada takılıyorsun.'],
    ['Everything is upside down here.', 'Burada her şey ters duruyor.'], ['The blood is going to my belly.', 'Kan göbeğime gitti.'],
  ],
  oops: [['Oops.', 'Hop.'], ['My hat!', 'Berem!']],
  sly: [['You saw nothing.', 'Sen bir şey görmedin.'], ['That was planned.', 'Bilerek düşürdüm.']],
  plop: [['Pardon, pardon.', 'Pardon, pardon.']],
  stand: [['Going back to my place.', 'Yerime geçiyorum.'], ['I was just leaving.', 'Ben de tam kalkıyordum.']],
};
/** A line for a stage of the upside-down scene. */
export const dangleLine = (stage: string) => {
  const all = DANGLES[stage];
  return all && pick(all[Math.floor(Math.random() * all.length)]!);
};

/** Stage lines, keyed by start time in seconds. */
const STAGE: [number, Pair | null][] = [
  [0.3, ['Hang on. What time is it?', 'Bir saniye. Saat kaç oldu?']],
  [1.75, ['HAPPY NEW YEEEAR!', 'MUTLU YILLAAAR!']],
  [7.6, null],
  [9.4, ['Look at that! I did that!', 'Şuna bak! Ben yaptım onu!']],
  [11.5, ['Everyone wishes for health and money…', 'Herkes sağlık, para diler…']],
  [13.5, ['I want 1 TB.', 'Ben 1 TB istiyorum.']],
  [16.2, null],
  [17.8, ['Meh. Just another day.', 'Amaaan, sıradan bir gün işte.']],
];
export const stageLine = (c: number) => {
  const now = STAGE.filter(([from]) => c >= from).at(-1)?.[1];
  return now ? pick(now) : '';
};
export const whimLine = (m: Mood | null) => (m && WHIMS[m] ? pick(WHIMS[m]) : undefined);

const CHEWING: Pair[] = [
  ['Is this a search warrant?', 'Arama izniniz var mı?'], ['Nothing to see in that folder.', 'O klasörde bir şey yok.'],
  ['Those are not mine.', 'Onlar benim değil.'], ['I want a lawyer.', 'Avukatımı istiyorum.'], ['Skip that one. Please.', 'Onu atla. Lütfen.'],
];
export const scanLine = (sec: number) => pick(CHEWING[Math.floor(sec / 3) % CHEWING.length]!);

/** Belly's line on each empty page before a scan. */
const BLUFFS: Partial<Record<View, Pair>> = {
  map: ['A map? You would only get lost.', 'Harita mı? Boş ver, kaybolursun.'],
  boys: ['Big files? In here? Come on.', 'Büyük dosya mı? Bende mi? Yok canım.'],
  clones: ['They are all different. I promise.', 'Hepsi birbirinden farklı. Söz.'],
  fossils: ['Nothing old here. Put the shovel down.', 'Burada eski bir şey yok. Küreği bırak.'],
  weight: ['The scale is broken.', 'Tartı bozuk.'],
  report: ['No need to put this in writing.', 'Bunu yazıya dökmeye gerek yok.'],
};
export const bluff = (v: View) => (BLUFFS[v] ? pick(BLUFFS[v]) : undefined);

/** First match wins. Tested against the full lower-case path. */
const DENIALS: [RegExp, Pair[]][] = [
  [/node_modules/, [['It was one button. It brought 1,400 friends.', 'Tek bir buton içindi. 1.400 arkadaşını getirmiş.']]],
  [/\.(gguf|safetensors|onnx|ckpt)$|huggingface|ollama|lmstudio/, [['I am not full. I am intelligent.', 'Tok değilim. Zekiyim.']]],
  [/docker|\.(vmdk|vhdx?|qcow2|vdi|raw)$|parallels|utm|virtualbox/, [['There is another computer in there. Ask him.', 'İçeride başka bir bilgisayar var. Ona sorun.']]],
  [/deriveddata|coresimulator|xcode/, [['Xcode force-fed me. I am the victim here.', 'Xcode zorla yedirdi. Mağdur benim.']]],
  [/mobilesync/, [['Your phone asked me to hold that.', 'Telefonun “şunu tutsana” dedi.']]],
  [/cache/, [['Those are just crumbs.', 'Kırıntı onlar ya.']]],
  [/steam|epic games|\.(pak|ucas|vpk)$/, [['One more match and I will delete it.', 'Son bir maç, sonra silerim.']]],
  [/\.(dmg|pkg|msi|iso|exe)$/, [['We used it once. It was special.', 'Bir kere kullandık. Özeldi.']]],
  [/\.(zip|rar|7z|tar|gz|tgz|xz|zst)$/, [['It is compressed. I am basically on a diet.', 'Sıkıştırılmış o. Diyetteyim sayılır.']]],
  [/\.(mp4|mov|mkv|avi|webm|m4v)$|movies|videos/, [['I was going to watch that.', 'Onu izleyecektim.']]],
  [/\.(mp3|wav|flac|m4a|aiff?)$|music/, [['You used to have taste.', 'Eskiden zevkin vardı.']]],
  [/photoslibrary|\.(jpe?g|png|heic|raw|cr[23]|nef|arw|dng)$|pictures/, [['You took 14 photos of the same cat.', 'Aynı kedinin 14 fotoğrafını çekmişsin.']]],
  [/\.(psd|psb|blend|fig|sketch)$/, [['final_FINAL_v7. Obviously important.', 'son_SON_v7. Belli ki önemli.']]],
  [/\.log$|logs/, [['Nobody read it, so I ate it.', 'Kimse okumuyordu, ben de yedim.']]],
  [/downloads/, [['I have never even been to Downloads.', 'Ben Downloads’a hiç gitmedim ki.']]],
  [/\.app$|applications|program files/, [['It said free download.', 'Ücretsiz indir yazıyordu.']]],
  [/system|windows/, [['That one is the landlord’s.', 'O ev sahibinin.']]],
];
const GENERIC: Pair[] = [
  ['Never seen it in my life.', 'Hayatımda ilk kez görüyorum.'], ['Someone planted that.', 'Onu oraya biri koymuş.'],
  ['Define “ate”.', '“Yemek”ten kastınız ne?'], ['It was already open.', 'Paketi zaten açıktı.'],
  ['I was holding it for a friend.', 'Bir arkadaşın, bende duruyor.'], ['My doctor recommended it.', 'Doktorum önerdi.'],
];
/** `again` is the number of times Belly has already been asked about this item. */
export function denial(item: Item, again = 0) {
  const path = `${item.place}/${item.name}`.toLowerCase();
  // A match on the item name takes priority over one on its path.
  const hit = DENIALS.find(([re]) => re.test(item.name.toLowerCase())) ?? DENIALS.find(([re]) => re.test(path));
  const lines = [...(hit?.[1] ?? []), ...GENERIC.slice(item.id % 6), ...GENERIC.slice(0, item.id % 6)];
  return pick(lines[again % lines.length]!);
}

const ERAS: [number, Pair][] = [
  [15, ['Precambrian', 'Prekambriyen']], [10, ['Jurassic', 'Jura']], [7, ['Ice Age', 'Buzul Çağı']],
  [4, ['Bronze Age', 'Tunç Çağı']], [2, ['Middle Ages', 'Orta Çağ']], [0, ['Early Modern', 'Yeni Çağ']],
];
export const era = (years: number) => pick(ERAS.find(([y]) => years >= y)![1]);
