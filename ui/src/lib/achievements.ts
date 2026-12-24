/** [English title, Turkish title, English how, Turkish how, secret?] */
export const ACHIEVEMENTS = {
  first_bite: ['Caught red-handed', 'Suçüstü', 'Finish your first scan', 'İlk taramanı bitir', false],
  first_diet: ['Make him spit it out', 'Tükür onu', 'Send something to the toilet', 'Klozete bir şey gönder', false],
  spit_100: ['Personal trainer', 'Özel diyetisyen', 'Clean 100 GB in total', 'Toplamda 100 GB temizle', false],
  flush: ['Courtesy flush', 'Sifonu çeken sen oldun', 'Flush the toilet', 'Sifonu çek', false],
  clones: ['Execute Order 66', 'Klonlar düştü', 'Find 1 GB of duplicates', '1 GB kopya dosya bul', false],
  only_child: ['Only child', 'Tek çocuk', 'Hunt duplicates and find none', 'Kopya ara, hiç bulama', false],
  heavy_modules: ['Heaviest object in the universe', 'Evrenin en ağır cismi', '10 GB of node_modules', '10 GB node_modules', false],
  carbon: ['Carbon dated', 'Karbon testi yapıldı', 'Find a file older than 10 years', '10 yıldan eski dosya bul', false],
  million: ['He counted them all', 'Tek tek saydı', 'Scan a million files', 'Bir milyon dosya tara', false],
  stop_poking: ['Stop poking my belly.', 'Göbeğimi dürtme artık.', 'Poke Belly 10 times in a row', "Belly'yi arka arkaya 10 kez dürt", true],
  go_to_sleep: ['Go to sleep bro.', 'Git yat kanka.', 'Scan at 3 am', 'Gece 03.00’te tarama yap', true],
  nice: ['Nice.', 'Nice.', 'Have exactly 69 GB free', 'Tam 69 GB boş alanın olsun', true],
  interesting: ['Interesting.', 'İlginç.', 'Use exactly 420 GB', 'Tam 420 GB kullan', true],
  final_form: ['The final form.', 'Son formu bu.', 'Use more than 1 TB', '1 TB’tan fazla kullan', true],
  lonely: ['You left me alone with the bytes.', 'Beni baytlarla baş başa bıraktın.', 'Stay away for 30 days', '30 gün uğrama', true],
  fun_police: ['Fun police', 'Eğlence zabıtası', 'Turn off every joke', 'Bütün şakaları kapat', true],
} as const;
export type AchievementId = keyof typeof ACHIEVEMENTS;
