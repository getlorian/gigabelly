/**
 * User-facing error messages. The engine sends only a code word (see
 * trouble.rs). Raw system text goes to the console, never to the screen. Every
 * entry says what happened, whether anything was lost and what to do next.
 */
import { api } from './api';
import { errorCode } from './errorcode';
import { lang, jokes, type View } from './state.svelte';

type Pair = readonly [en: string, tr: string];
export type Fix = 'finder' | 'disk' | 'trash' | 'rescan' | 'keep' | 'apps' | 'releases';
interface Trouble {
  /** Belly's wording. Shown when jokes are on. */
  say: Pair;
  plain: Pair;
  help: Pair;
  fix?: Fix;
}

const TROUBLES = {
  finder_denied: {
    say: ['I can’t reach the handle.', 'Sifona elim yetişmedi.'], plain: ['The trash was not emptied', 'Çöp boşaltılamadı'], fix: 'finder',
    help: ['Finder empties the trash, and I am not allowed to ask it. Nothing was erased. You can allow it in Settings, under Finder.', 'Çöpü Finder boşaltıyor ama ona seslenmeme izin yok. Hiçbir şey silinmedi. Ayarlar’da GigaBelly’nin altındaki Finder’ı açman yeter.'],
  },
  finder_declined: {
    say: ['Fine, I’ll leave it.', 'Tamam, çekmiyorum.'], plain: ['The trash was not emptied', 'Çöp boşaltılmadı'],
    help: ['Finder was told to stop.', 'Finder’da vazgeçildi.'],
  },
  finder_slow: {
    say: ['That was a big one. Still going down.', 'Büyük lokmaymış, hâlâ gidiyor.'], plain: ['Finder is taking long', 'Finder uzun sürüyor'],
    help: ['It may still be emptying the trash. Look again in a moment.', 'Çöpü hâlâ boşaltıyor olabilir. Birazdan yeniden bak.'],
  },
  finder_away: {
    say: ['Finder isn’t answering me.', 'Finder bana cevap vermiyor.'], plain: ['Finder is not running', 'Finder çalışmıyor'],
    help: ['Click Finder in the Dock, then try again.', 'Dock’tan Finder’a tıkla, sonra yeniden dene.'],
  },
  flush_failed: {
    say: ['The toilet is clogged.', 'Klozet tıkandı.'], plain: ['The trash could not be emptied completely', 'Çöp tam boşaltılamadı'], fix: 'trash',
    help: ['Something in there may be locked or in use. Have a look inside.', 'İçindeki bir şey kilitli ya da kullanımda olabilir. Bir bak istersen.'],
  },
  denied: {
    say: ['They won’t let me in.', 'Beni içeri almadılar.'], plain: ['No permission', 'İzin yok'], fix: 'disk',
    help: ['The system does not allow this without permission.', 'Sistem buna izin vermiyor.'],
  },
  gone: {
    say: ['It was here a moment ago. I swear.', 'Az önce buradaydı. Yemin ederim.'], plain: ['No longer there', 'Artık yerinde değil'], fix: 'rescan',
    help: ['It was moved or deleted. A new scan refreshes the list.', 'Taşınmış ya da silinmiş. Yeniden tararsan liste yenilenir.'],
  },
  full: {
    say: ['Not even room for a crumb.', 'Kırıntıya bile yer kalmamış.'], plain: ['The disk is full', 'Disk dolu'],
    help: ['Free up a little space first, then try again.', 'Önce biraz yer aç, sonra yeniden dene.'],
  },
  read_only: {
    say: ['Look, don’t touch.', 'Bakmak serbest, dokunmak yasak.'], plain: ['This disk is read-only', 'Bu disk salt okunur'],
    help: ['Nothing on this disk can be changed.', 'Bu diskte hiçbir şey değiştirilemiyor.'],
  },
  in_use: {
    say: ['Someone is still chewing on that.', 'Onu hâlâ biri çiğniyor.'], plain: ['In use by another app', 'Başka bir uygulama kullanıyor'],
    help: ['Close the app that uses it, then try again.', 'Kullanan uygulamayı kapatıp yeniden dene.'],
  },
  no_trash: {
    say: ['There is no toilet over there.', 'Orada tuvalet yok.'], plain: ['This disk has no trash', 'Bu diskin çöpü yok'],
    help: ['I only remove things you can get back, so I left it alone.', 'Yalnızca geri alınabilecek şeyleri kaldırıyorum, o yüzden dokunmadım.'],
  },
  declined: {
    say: ['Fine, I’ll leave it.', 'Tamam, dokunmuyorum.'], plain: ['Stopped', 'Durduruldu'],
    help: ['It was cancelled before it finished.', 'Bitmeden vazgeçildi.'],
  },
  not_folder: {
    say: ['I can’t bite into that.', 'Bunu ısıramıyorum.'], plain: ['That place can’t be used', 'Bu konum kullanılamıyor'],
    help: ['Pick an ordinary folder on this computer.', 'Bu bilgisayardaki sıradan bir klasörü seç.'],
  },
  no_disk: {
    say: ['Where did that disk go? Wasn’t me.', 'O disk nereye gitti? Ben yemedim.'], plain: ['The disk is not connected', 'Disk bağlı değil'],
    help: ['Plug it back in, then try again.', 'Yeniden takıp bir daha dene.'],
  },
  no_home: {
    say: ['I can’t find your folder.', 'Klasörünü bulamadım.'], plain: ['Your home folder was not found', 'Ana klasörün bulunamadı'],
    help: ['Pick a folder to scan yourself.', 'Taranacak klasörü kendin seç.'],
  },
  busy: {
    say: ['One bite at a time, please.', 'Ağzım dolu, bir dakika.'], plain: ['Already working', 'Zaten çalışıyor'],
    help: ['Wait for the current search to finish, or stop it.', 'Süren işin bitmesini bekle ya da durdur.'],
  },
  no_scan: {
    say: ['You haven’t looked inside me yet.', 'Daha içime bakmadın ki.'], plain: ['Nothing scanned yet', 'Henüz tarama yapılmadı'], fix: 'rescan',
    help: ['Scan first, then this works.', 'Önce bir tara, sonra bu da çalışır.'],
  },
  undo_lost: {
    say: ['That one is long gone.', 'O çoktan gitti.'], plain: ['No longer in the trash', 'Artık çöpte değil'],
    help: ['The trash was emptied or the file was taken out of it.', 'Çöp boşaltılmış ya da dosya oradan alınmış.'],
  },
  undo_away: {
    say: ['It went out with that disk.', 'O diskle birlikte çıktı.'], plain: ['Its disk is not connected', 'Diski bağlı değil'],
    help: ['It is in the trash of that disk. Plug it back in, then try again.', 'O diskin çöpünde duruyor. Diski yeniden takıp bir daha dene.'],
  },
  undo_taken: {
    say: ['Someone is sitting in its place.', 'Yerine başkası oturmuş.'], plain: ['Something new is in its place', 'Yerinde yeni bir şey var'], fix: 'trash',
    help: ['Nothing was overwritten. The old one is still in the trash.', 'Hiçbir şeyin üstüne yazılmadı. Eskisi hâlâ çöpte.'],
  },
  undo_order: {
    say: ['One at a time, last in, first out.', 'Sırayla. Son yutulan önce çıkar.'], plain: ['A later cleanup has to come back first', 'Önce daha yeni bir temizlik geri alınmalı'],
    help: ['A later cleanup took the folder this was in. Put that one back first. Nothing is lost.', 'Bunun durduğu klasör daha sonraki bir temizlikte çöpe gitti. Önce onu geri al. Kaybolan bir şey yok.'],
  },
  keep_lost: {
    // No joke in either variant: data the user relied on is lost.
    say: ['Your “Hands off” list is lost', '“Dokunulmayacaklar” listen kayboldu'], plain: ['Your “Hands off” list is lost', '“Dokunulmayacaklar” listen kayboldu'], fix: 'keep',
    help: ['The settings file was damaged. Nothing can be removed until you have checked the list. Your files are untouched.', 'Ayar dosyası bozulmuş. Listeyi gözden geçirene kadar hiçbir şey silinemez. Dosyalarına bir şey olmadı.'],
  },
  rescued: {
    say: ['Found it. Behind the couch.', 'Buldum. Koltuğun arkasındaymış.'], plain: ['Your settings were repaired', 'Ayarların onarıldı'], fix: 'keep',
    help: ['The settings file was damaged and has been repaired. Take a look at the “Hands off” list to be sure.', 'Ayar dosyası bozulmuştu, onarıldı. İçin rahat etsin diye “Dokunulmayacaklar” listesine bir bak.'],
  },
  app_stayed: {
    say: ['The app is staying, so its things stay.', 'Uygulama kaldıysa eşyası da kalır.'], plain: ['Left alone because the app could not be removed', 'Uygulama kaldırılamadığı için dokunulmadı'],
    help: ['Its data was not touched.', 'Verilerine dokunulmadı.'],
  },
  app_running: {
    say: ['It is still chewing. Let it swallow first.', 'Ağzı hâlâ dolu. Önce bir yutsun.'], plain: ['The program is still running', 'Program hâlâ çalışıyor'], fix: 'apps',
    help: ['Close it, also next to the clock, then try again.', 'Kapatıp yeniden dene. Saatin yanındaki simgelere de bak.'],
  },
  app_kept: {
    say: ['You told me: hands off.', 'Dokunma demiştin.'], plain: ['On your “Hands off” list', '“Dokunulmayacaklar” listende'], fix: 'keep',
    help: ['Its folder is on the “Hands off” list. Nothing was removed.', 'Klasörü “Dokunulmayacaklar” listende. Hiçbir şey kaldırılmadı.'],
  },
  no_uninstaller: {
    say: ['It came in, but there is no way out.', 'Girmiş ama çıkış kapısı yok.'], plain: ['Its uninstaller could not be opened', 'Kaldırıcısı açılamadı'], fix: 'apps',
    help: ['It may be missing or damaged. Nothing was removed. Try it in Windows Settings.', 'Eksik ya da bozuk olabilir. Hiçbir şey kaldırılmadı. Windows Ayarları’ndan dene.'],
  },
  no_store: {
    say: ['I knocked. Nobody opened.', 'Kapıyı çaldım, açan olmadı.'], plain: ['The store could not be opened', 'Mağaza uygulaması açılamadı'],
    help: ['The app that installed this may be missing. Nothing was removed. Install it again, then retry.', 'Bunu kuran uygulama silinmiş olabilir. Hiçbir şey kaldırılmadı. Onu yeniden kurup bir daha dene.'],
  },
  move_first: {
    say: ['I need a home first.', 'Önce bana bir ev lazım.'], plain: ['Move GigaBelly to Applications first', 'Önce GigaBelly’yi Uygulamalar’a taşı'],
    help: ['Drag it into the Applications folder, open it from there and try again.', 'Uygulamalar klasörüne sürükle, oradan aç, sonra yeniden dene.'],
  },
  erase_kept: {
    say: ['You told me: hands off.', 'Dokunma demiştin.'], plain: ['On your “Hands off” list', '“Dokunulmayacaklar” listende'], fix: 'keep',
    help: ['It is still in the trash and can be put back.', 'Hâlâ çöpte, geri alabilirsin.'],
  },
  erase_place: {
    say: ['That is not my toilet.', 'Orası benim tuvaletim değil.'], plain: ['Not in a trash folder', 'Çöp klasöründe değil'],
    help: ['It was left alone to be safe.', 'Ne olur ne olmaz diye dokunulmadı.'],
  },
  copy_away: {
    say: ['I can’t see the other one from here.', 'Ötekini buradan göremiyorum.'], plain: ['Its copy on the other disk cannot be checked', 'Öteki diskteki kopyası doğrulanamıyor'],
    help: ['Connect that disk, then try again. This may be the only copy left.', 'O diski takıp yeniden dene. Bu, kalan son kopya olabilir.'],
  },
  move_changed: {
    say: ['It moved while I was carrying it.', 'Taşırken kıpırdadı.'], plain: ['It changed during the move', 'Taşınırken değişti'],
    help: ['The original is where it was. Close the app that uses it, then try again.', 'Aslı yerinde duruyor. Kullanan uygulamayı kapatıp yeniden dene.'],
  },
  move_differs: {
    say: ['The copy came out wrong.', 'Kopya aslına benzemedi.'], plain: ['The copy does not match the original', 'Kopya aslıyla aynı değil'],
    help: ['The original is where it was. That disk may be failing.', 'Aslı yerinde duruyor. O disk bozuluyor olabilir.'],
  },
  move_stayed: {
    say: ['Now there are two of them.', 'Şimdi iki tane oldu.'], plain: ['Copied, but the original could not be removed', 'Kopyalandı ama aslı kaldırılamadı'],
    help: ['The copy is complete and the original is where it was.', 'Kopya tamam, aslı da yerinde duruyor.'],
  },
  move_crashed: {
    say: ['I dropped the box.', 'Koliyi düşürdüm.'], plain: ['The move stopped early', 'Taşıma yarıda kaldı'],
    help: ['Nothing is lost. What was not finished is still at its old place.', 'Kaybolan bir şey yok. Bitmeyenler eski yerinde duruyor.'],
  },
  stale_plan: {
    say: ['Wait, the menu has changed.', 'Dur, menü değişti.'], plain: ['The list has changed', 'Liste değişti'],
    help: ['Nothing was removed. Please choose and confirm again.', 'Hiçbir şey kaldırılmadı. Yeniden seçip onaylaman gerekiyor.'],
  },
  scan_crashed: {
    say: ['Something went down the wrong way.', 'Lokma boğazıma kaçtı.'], plain: ['The scan stopped early', 'Tarama yarıda kaldı'], fix: 'rescan',
    help: ['Your files are untouched. Try the scan again.', 'Dosyalarına bir şey olmadı. Taramayı yeniden dene.'],
  },
  hunt_crashed: {
    say: ['I lost count of the clones.', 'Klonları sayarken şaşırdım.'], plain: ['The search stopped early', 'Arama yarıda kaldı'],
    help: ['Your files are untouched. Try again.', 'Dosyalarına bir şey olmadı. Yeniden dene.'],
  },
  update_failed: {
    say: ['Nobody is picking up at GitHub.', 'GitHub telefonu açmıyor.'], plain: ['Could not check for a new version', 'Yeni sürüme bakılamadı'],
    help: ['Check your internet connection and try again.', 'İnternet bağlantına bak, sonra yeniden dene.'],
  },
  update_not_installed: {
    say: ['The new outfit didn’t fit.', 'Yeni kıyafet üstüme olmadı.'], plain: ['The update was not installed', 'Güncelleme kurulamadı'], fix: 'releases',
    help: ['The version you have still works and nothing was lost. Try again, or download the new one yourself.', 'Şimdiki sürüm çalışmaya devam ediyor, kaybolan bir şey yok. Yeniden dene ya da yenisini kendin indir.'],
  },
  unknown: {
    say: ['Hiccup. That one wasn’t planned.', 'Hık. Bu hesapta yoktu.'], plain: ['Something went wrong', 'Bir şey ters gitti'],
    help: ['Try again. If it keeps happening, restart GigaBelly.', 'Yeniden dene. Sürerse GigaBelly’yi kapatıp aç.'],
  },
} as const satisfies Record<string, Trouble>;

const SAME: Record<string, keyof typeof TROUBLES> = { no_node: 'gone' };
const FIXES: Record<Fix, Pair> = {
  finder: ['Open Settings', 'Ayarları aç'], disk: ['Give permission', 'İzin ver'],
  trash: ['Open the trash', 'Çöpü aç'], rescan: ['New scan', 'Yeni tarama'], keep: ['See the list', 'Listeyi gör'],
  releases: ['Open the download page', 'İndirme sayfasını aç'],
  apps: ['Open Windows Settings', 'Windows Ayarları’nı aç'],
};
const pick = (p: Pair) => p[lang() === 'tr' ? 1 : 0];

/** Returns the entry for a thrown value. */
export function find(e: unknown): Trouble {
  const word = String(e).split(':')[0]!.trim();
  const name = SAME[word] ?? word;
  return Object.hasOwn(TROUBLES, name) ? TROUBLES[name as keyof typeof TROUBLES] : TROUBLES.unknown;
}
export function explain(e: unknown) {
  const x = find(e);
  return { title: pick(jokes() ? x.say : x.plain), help: pick(x.help), fix: x.fix };
}
/** True if there is no specific message, so the cause is probably a defect. */
export const unexpected = (e: unknown) => find(e) === TROUBLES.unknown;

let last: string | null = null;
/** Remembers the code of an error for a problem report. */
export function note(e: unknown) {
  last = errorCode(e);
  api.noteError(last).catch(console.warn);
}
export const lastCode = () => last;
/** Short message for lists. */
export const brief = (e: unknown) => pick(find(e).plain);

export const fixName = (f: Fix) => pick(FIXES[f]);
export function repair(f: Fix, go: (v: View) => void): Promise<void> | void {
  if (f === 'rescan') return go('check');
  if (f === 'keep') return go('prefs');
  if (f === 'apps') return api.openAppSettings();
  if (f === 'releases') return api.openReleases();
  return f === 'trash' ? api.toiletOpen() : api.openPrivacySettings(f);
}
