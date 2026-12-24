import type { Pair } from './i18n';

export type Group = 'clean' | 'scan' | 'dev' | 'secret';
/** Counters stored on this computer. `cleaned`, `clones` and `dev` are bytes. */
export type Stat =
  | 'cleaned' | 'clones' | 'dev' | 'photos' | 'fossils' | 'apps' | 'files' | 'throws'
  | 'clean_days' | 'flush_days' | 'weeks' | 'days';
export const IN_BYTES: ReadonlySet<Stat> = new Set(['cleaned', 'clones', 'dev']);

export interface Achievement {
  group: Group; name: Pair; how: Pair;
  /** Unlocks when the counter reaches this value. Byte counters are given in GB. */
  goal?: readonly [Stat, number];
}

/**
 * Must be reachable on any computer: no goal may depend on the size of the disk or on
 * one operating system. What only developers can reach belongs to `dev`, which is not
 * part of the total. Ids are stored: lowercase letters, digits and underscores.
 */
export const ACHIEVEMENTS = {
  spit_100: { group: 'clean', name: ['Personal trainer', 'Özel diyetisyen'], how: ['Clean 100 GB in total', 'Toplamda 100 GB temizle'], goal: ['cleaned', 100] },
  spit_500: { group: 'clean', name: ['Stomach of steel', 'Mide değil depo'], how: ['Clean 500 GB in total', 'Toplamda 500 GB temizle'], goal: ['cleaned', 500] },
  spit_2000: { group: 'clean', name: ['He weighs nothing now', 'Bir deri bir kemik'], how: ['Clean 2,000 GB in total', 'Toplamda 2.000 GB temizle'], goal: ['cleaned', 2000] },
  big_gulp: { group: 'clean', name: ['All at once', 'Tek seferde'], how: ['Clean 25 GB in one go', 'Tek temizlikte 25 GB at'] },
  comeback: { group: 'clean', name: ['The comeback', 'Büyük dönüş'], how: ['Bring a disk that was 90% full down to 70%', '%90 dolmuş diski %70’e indir'] },
  clean_days_10: { group: 'clean', name: ['It’s a habit now', 'Alışkanlık oldu'], how: ['Clean at least 1 GB on 10 different days', '10 ayrı günde en az 1 GB temizle'], goal: ['clean_days', 10] },
  clean_days_50: { group: 'clean', name: ['Housekeeper of the year', 'Yılın temizlikçisi'], how: ['Clean at least 1 GB on 50 different days', '50 ayrı günde en az 1 GB temizle'], goal: ['clean_days', 50] },
  flush_10: { group: 'clean', name: ['Knows the plumbing', 'Tesisatçı'], how: ['Flush on 10 different days', '10 ayrı günde sifonu çek'], goal: ['flush_days', 10] },
  flush_50: { group: 'clean', name: ['The pipes know your name', 'Borular adını biliyor'], how: ['Flush on 50 different days', '50 ayrı günde sifonu çek'], goal: ['flush_days', 50] },
  clones_5: { group: 'clean', name: ['There can be only one', 'Bir tane yeter'], how: ['Remove 5 GB of duplicates', '5 GB kopya dosya sil'], goal: ['clones', 5] },
  clones_50: { group: 'clean', name: ['The clone war is over', 'Klon savaşı bitti'], how: ['Remove 50 GB of duplicates', '50 GB kopya dosya sil'], goal: ['clones', 50] },
  photos_100: { group: 'clean', name: ['Pick the good one', 'İyisini seç'], how: ['Remove 100 look-alike photos', '100 benzer fotoğraf sil'], goal: ['photos', 100] },
  photos_1000: { group: 'clean', name: ['Photo editor', 'Fotoğraf editörü'], how: ['Remove 1,000 look-alike photos', '1.000 benzer fotoğraf sil'], goal: ['photos', 1000] },
  apps_10: { group: 'clean', name: ['Not on the guest list', 'Davetli değildi'], how: ['Uninstall 10 apps', '10 uygulama kaldır'], goal: ['apps', 10] },
  apps_40: { group: 'clean', name: ['Buffet closed', 'Büfe kapandı'], how: ['Uninstall 40 apps', '40 uygulama kaldır'], goal: ['apps', 40] },
  fossils_25: { group: 'clean', name: ['Museum thief', 'Müze hırsızı'], how: ['Remove 25 pieces from the Fossil Museum', 'Fossil Museum’dan 25 parça sil'], goal: ['fossils', 25] },
  fossils_250: { group: 'clean', name: ['The museum is empty', 'Müze boşaldı'], how: ['Remove 250 pieces from the Fossil Museum', 'Fossil Museum’dan 250 parça sil'], goal: ['fossils', 250] },

  weeks_10: { group: 'scan', name: ['Regular check-up', 'Düzenli kontrol'], how: ['Scan in 10 different weeks', '10 ayrı haftada tarama yap'], goal: ['weeks', 10] },
  weeks_26: { group: 'scan', name: ['Half a year on the scale', 'Yarım yıl tartıda'], how: ['Scan in 26 different weeks', '26 ayrı haftada tarama yap'], goal: ['weeks', 26] },
  weeks_52: { group: 'scan', name: ['Never missed a weigh-in', 'Tartıyı hiç kaçırmadı'], how: ['Scan in 52 different weeks', '52 ayrı haftada tarama yap'], goal: ['weeks', 52] },
  year: { group: 'scan', name: ['One year together', 'Birlikte bir yıl'], how: ['Use GigaBelly for a year', 'GigaBelly’yi bir yıldır kullan'], goal: ['days', 365] },
  files_10m: { group: 'scan', name: ['He counted them all', 'Tek tek saydı'], how: ['Scan 10 million files in total', 'Toplamda 10 milyon dosya tara'], goal: ['files', 10_000_000] },
  files_100m: { group: 'scan', name: ['Lost count twice', 'İki kere şaşırdı'], how: ['Scan 100 million files in total', 'Toplamda 100 milyon dosya tara'], goal: ['files', 100_000_000] },
  deep: { group: 'scan', name: ['Is there a bottom?', 'Bunun dibi var mı?'], how: ['Go 12 folders deep in the Belly Map', 'Belly Map’te 12 klasör derine in'] },
  only_child: { group: 'scan', name: ['Only child', 'Tek çocuk'], how: ['Search for duplicates from 1 MB and find none', '1 MB’tan başlayarak kopya ara, hiç bulama'] },

  heavy_modules: { group: 'dev', name: ['Heaviest object in the universe', 'Evrenin en ağır cismi'], how: ['Have 10 GB of node_modules', '10 GB node_modules biriktir'] },
  dev_50: { group: 'dev', name: ['Works on my machine', 'Bende çalışıyor'], how: ['Clean 50 GB on the Dev Calories page', 'Dev Calories sayfasından 50 GB temizle'], goal: ['dev', 50] },
  dev_250: { group: 'dev', name: ['Rebuild everything', 'Baştan derle'], how: ['Clean 250 GB on the Dev Calories page', 'Dev Calories sayfasından 250 GB temizle'], goal: ['dev', 250] },
  polyglot: { group: 'dev', name: ['One of each', 'Her birinden bir tane'], how: ['Have 6 kinds of developer leftovers at once', 'Aynı anda 6 çeşit yazılımcı artığın olsun'] },

  stop_poking: { group: 'secret', name: ['Stop poking my belly.', 'Göbeğimi dürtme artık.'], how: ['Poke Belly 50 times in a row', 'Belly’yi arka arkaya 50 kez dürt'] },
  throws_50: { group: 'secret', name: ['Frequent flyer', 'Sık uçan yolcu'], how: ['Throw Belly 50 times', 'Belly’yi 50 kez fırlat'], goal: ['throws', 50] },
  hanging: { group: 'secret', name: ['Look up', 'Yukarı bak'], how: ['Catch Belly hanging upside down', 'Belly’yi baş aşağı sarkarken yakala'] },
  impostor: { group: 'secret', name: ['Totally a regular app', 'Gayet normal bir uygulama'], how: ['Find Belly among your apps', 'Belly’yi uygulamaların arasında bul'] },
  indecisive: { group: 'secret', name: ['On second thought', 'Vazgeçtim'], how: ['Put back a cleanup of 10 GB or more', '10 GB ya da daha büyük bir temizliği geri al'] },
  go_to_sleep: { group: 'secret', name: ['Go to sleep bro.', 'Git yat kanka.'], how: ['Scan at 3 am', 'Gece 03.00’te tarama yap'] },
  new_year: { group: 'secret', name: ['New year, same belly', 'Yeni yıl, aynı göbek'], how: ['Scan on January 1', '1 Ocak’ta tarama yap'] },
  friday_13: { group: 'secret', name: ['Nothing bad happened', 'Bir şey olmadı'], how: ['Clean something on a Friday the 13th', 'Ayın 13’ü cumaya gelince temizlik yap'] },
  nice: { group: 'secret', name: ['Nice.', 'Nice.'], how: ['Have exactly 69 GB free', 'Tam 69 GB boş alanın olsun'] },
  answer: { group: 'secret', name: ['The answer', 'Cevap bu'], how: ['Have a disk that is exactly 42.0% full', 'Diskin tam %42,0 dolu olsun'] },
  lonely: { group: 'secret', name: ['You left me alone with the bytes.', 'Beni baytlarla baş başa bıraktın.'], how: ['Stay away for 30 days', '30 gün uğrama'] },
  fun_police: { group: 'secret', name: ['Fun police', 'Eğlence zabıtası'], how: ['Turn off every joke', 'Bütün şakaları kapat'] },
} as const satisfies Record<string, Achievement>;
export type AchievementId = keyof typeof ACHIEVEMENTS;
export const LIST = Object.entries(ACHIEVEMENTS) as [AchievementId, Achievement][];
