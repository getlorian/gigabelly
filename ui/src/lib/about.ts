/**
 * Short explanations of well-known folders and files. Free of interface state, so
 * that `about.test.mjs` can load it alone.
 */
import type { Pair } from './i18n';

/** `rule` refers to the text of a cleanup rule in i18n.ts. */
export type Known = { rule: string } | { what: Pair; after: Pair };

/** Matched against the path in lower case with "/" as separator and "~" for the home folder. The first match wins. */
export const KNOWN: readonly (readonly [RegExp, Known])[] = [
  [/^~\/library$/, {
    what: ['Where your apps keep their settings and data.', 'Uygulamalarının ayarlarını ve verilerini tuttuğu yer.'],
    after: ['Do not remove it as a whole. Look inside for what is large.', 'Bütün olarak silinmemeli. İçine girip neyin büyük olduğuna bak.'],
  }],
  [/^~\/library\/caches$/, { rule: 'app_cache' }],
  [/^~\/library\/caches\/(jetbrains\/[a-z]+\d{4}\.\d+|google\/androidstudio[^\/]*)(\/localhistory)?$/, { rule: 'ide_history' }],
  [/^~\/library\/caches\/pypoetry\/virtualenvs(\/[^\/]+)?$/, { rule: 'venv' }],
  [/^~\/library\/caches\/(jetbrains|google|pypoetry)$/, {
    what: ['Caches of several programs in one folder.', 'Birkaç programın önbellekleri tek klasörde.'],
    after: ['Not all of it comes back. “Junk files” shows which parts are safe.', 'Hepsi geri gelmez. Hangilerinin güvenle silineceğini “Gereksiz dosyalar” gösteriyor.'],
  }],
  [/^~\/(library\/caches|\.cache|appdata\/local)\/(ms-playwright(-go)?|puppeteer|cypress)$/, { rule: 'test_browsers' }],
  [/^~\/library\/caches\/[^\/]+$/, { rule: 'app_cache' }],
  [/^~\/library\/logs(\/[^\/]+)?$/, { rule: 'logs' }],
  [/^~\/library\/application support$/, {
    what: ['The main data of your apps: settings, downloads, saved games.', 'Uygulamalarının asıl verileri: ayarlar, indirilenler, oyun kayıtları.'],
    after: ['Apps would lose their data. Look inside for apps you no longer have.', 'Uygulamalar verilerini kaybeder. İçinde artık kullanmadığın uygulamalar var mı, ona bak.'],
  }],
  [/^~\/library\/application support\/mobilesync(\/backup(\/[^\/]+)?)?$/, { rule: 'phone_backup' }],
  [/^~\/library\/application support\/[^\/]+$/, {
    what: ['Data of one app: settings, downloads, saved work.', 'Tek bir uygulamanın verileri: ayarlar, indirilenler, kayıtlar.'],
    after: ['The app starts as if it were new. What it kept only here is lost.', 'Uygulama ilk kez açılıyormuş gibi başlar. Yalnızca burada tuttukları gider.'],
  }],
  [/^~\/library\/containers\/com\.docker\.docker(\/data(\/vms)?)?$/, { rule: 'docker' }],
  [/\/docker\.raw$/, { rule: 'docker' }],
  [/^~\/appdata\/local\/docker(\/wsl)?$/, { rule: 'docker' }],
  [/^~\/library\/(group )?containers$/, {
    what: ['Every app from the App Store, and many others, has its own closed room here.', 'App Store uygulamalarının ve pek çok uygulamanın kendine ait kapalı bir odası var, hepsi burada.'],
    after: ['Apps would lose their data. Look inside for what is large.', 'Uygulamalar verilerini kaybeder. İçine girip neyin büyük olduğuna bak.'],
  }],
  [/^~\/library\/(group )?containers\/[^\/]+$/, {
    what: ['The closed room of one app, with its settings and files.', 'Tek bir uygulamanın kapalı odası. Ayarları ve dosyaları burada.'],
    after: ['The app starts as if it were new. What it kept only here is lost.', 'Uygulama ilk kez açılıyormuş gibi başlar. Yalnızca burada tuttukları gider.'],
  }],
  [/^~\/library\/mobile documents(\/com~apple~clouddocs)?$/, {
    what: ['Your iCloud Drive, as it is stored on this Mac.', 'iCloud Drive’ının bu Mac’teki hali.'],
    after: ['What you remove here also disappears from iCloud and your other devices.', 'Buradan sildiğin, iCloud’dan ve öbür cihazlarından da gider.'],
  }],
  [/^~\/library\/cloudstorage(\/[^\/]+)?$/, {
    what: ['Files of cloud services such as Dropbox, OneDrive or Google Drive.', 'Dropbox, OneDrive, Google Drive gibi bulut hizmetlerinin dosyaları.'],
    after: ['What you remove here also disappears from the cloud and your other devices.', 'Buradan sildiğin, buluttan ve öbür cihazlarından da gider.'],
  }],
  [/^~\/library\/messages(\/attachments)?$/, {
    what: ['Your messages, with the photos and videos in them.', 'Mesajların ve içlerindeki fotoğraf ve videolar.'],
    after: ['Your conversations could be lost. Remove large attachments in the Messages app instead.', 'Yazışmaların kaybolabilir. Büyük ekleri Mesajlar uygulamasından sil.'],
  }],
  [/^~\/library\/mail$/, {
    what: ['The emails and attachments the Mail app keeps on this Mac.', 'Mail uygulamasının bu Mac’te tuttuğu e-postalar ve ekleri.'],
    after: ['Mails kept only on this Mac would be lost. Clean up in the Mail app instead.', 'Yalnızca bu Mac’te duran postalar kaybolur. Temizliği Mail uygulamasından yap.'],
  }],
  [/^~\/library\/developer$/, {
    what: ['Files of Xcode: simulators, build files and device data.', 'Xcode’un dosyaları: simülatörler, derleme dosyaları ve cihaz verileri.'],
    after: ['“Junk files” shows what can go.', 'Neyin silinebileceğini “Gereksiz dosyalar” gösteriyor.'],
  }],
  [/^~\/library\/developer\/xcode\/deriveddata(\/[^\/]+)?$/, { rule: 'xcode_derived' }],
  [/^~\/library\/developer\/xcode\/archives$/, { rule: 'xcode_archives' }],
  [/^~\/library\/developer\/xcode\/\w+ devicesupport$/, { rule: 'xcode_devices' }],
  [/^~\/library\/developer\/coresimulator(\/devices)?$/, { rule: 'simulators' }],
  [/\.photoslibrary$/, {
    what: ['Your library of the Photos app: all photos and videos with your albums.', 'Fotoğraflar uygulamasının arşivi. Bütün fotoğrafların, videoların ve albümlerin.'],
    after: ['All of them would be lost if they are not in iCloud. Remove photos in the Photos app instead.', 'iCloud’da değillerse hepsi kaybolur. Fotoğrafları Fotoğraflar uygulamasından sil.'],
  }],
  [/(^~\/\.trash|\/\$recycle\.bin)$/, {
    what: ['The trash. Things you removed wait here.', 'Çöp. Sildiklerin burada bekliyor.'],
    after: ['Empty it on the trash page.', 'Çöp sayfasından boşaltabilirsin.'],
  }],
  [/^~\/downloads$/, {
    what: ['Everything you downloaded from the internet.', 'İnternetten indirdiğin her şey.'],
    after: ['Look inside. Old installers are often the largest part.', 'İçine bak. En çok yeri çoğu zaman eski kurulum dosyaları tutar.'],
  }],
  [/^~\/(desktop|documents|pictures|movies|videos|music)$/, {
    what: ['Your own files.', 'Kendi dosyaların.'],
    after: ['Nobody can bring these back for you. Look inside and decide one by one.', 'Bunları senin yerine kimse geri getiremez. İçine bakıp tek tek karar ver.'],
  }],
  [/\/node_modules$/, { rule: 'node_modules' }],
  [/^~\/\.ollama(\/models)?$/, { rule: 'ai_models' }],
  [/^~\/\.lmstudio(\/models)?$/, { rule: 'ai_models' }],
  [/^~\/\.cache\/(huggingface|torch)$/, { rule: 'ai_models' }],
  [/\.(gguf|safetensors)$/, { rule: 'ai_models' }],
  [/^~\/(\.npm|\.cargo\/(registry|git)|\.gradle\/(caches|wrapper(\/dists)?)|\.nuget\/packages|go\/pkg\/mod|\.pub-cache\/hosted|appdata\/local\/pub\/cache\/hosted|\.cache\/(pip|uv))$/, { rule: 'pkg_cache' }],
  [/^~\/\.rustup(\/toolchains(\/[^\/]+)?)?$/, { rule: 'rust_toolchains' }],
  [/^~\/(\.conda|(appdata\/local\/)?(miniconda|anaconda|miniforge)3)\/pkgs$/, { rule: 'conda_pkgs' }],
  [/^~\/(\.conda|(appdata\/local\/)?(miniconda|anaconda|miniforge)3)\/envs(\/[^\/]+)?$/, { rule: 'venv' }],
  [/^~\/\.m2\/repository$/, { rule: 'maven' }],
  [/^~\/\.android\/avd$/, { rule: 'android_avd' }],
  [/^~\/(library\/android|appdata\/local\/android|android)\/sdk\/system-images(\/[^\/]+)?$/, { rule: 'android_images' }],
  [/^(\/opt\/homebrew|\/usr\/local\/cellar)$/, {
    what: ['Programs installed with Homebrew.', 'Homebrew ile kurulan programlar.'],
    after: ['Those programs would stop working. To remove old versions, run: brew cleanup', 'O programlar çalışmaz olur. Eski sürümleri silmek için çalıştır: brew cleanup'],
  }],
  [/^\/applications$/, {
    what: ['Your installed apps.', 'Kurulu uygulamaların.'],
    after: ['Remove apps on the Apps page, together with what they left behind.', 'Uygulamaları Uygulamalar sayfasından, bıraktıklarıyla birlikte kaldır.'],
  }],
  [/\.app$/, {
    what: ['An app.', 'Bir uygulama.'],
    after: ['Remove it on the Apps page, together with what it left behind.', 'Uygulamalar sayfasından, bıraktıklarıyla birlikte kaldır.'],
  }],
  [/^\/(system|usr|bin|sbin)$/, {
    what: ['macOS itself.', 'macOS’in kendisi.'],
    after: ['Your Mac needs it to run.', 'Mac’inin çalışması için gerekli.'],
  }],
  [/^\/library$/, {
    what: ['Data that apps share between everyone who uses this Mac.', 'Uygulamaların bu Mac’i kullanan herkes için ortak tuttuğu veriler.'],
    after: ['Apps would stop working. Look inside for what is large.', 'Uygulamalar çalışmaz olur. İçine girip neyin büyük olduğuna bak.'],
  }],
  [/^\/private(\/var(\/vm)?)?$/, {
    what: ['Working files of macOS, including memory it moves to the disk.', 'macOS’in çalışma dosyaları. Belleğe sığmayıp diske yazılanlar da burada.'],
    after: ['macOS looks after it. A restart often makes it smaller.', 'macOS kendisi ilgileniyor. Bilgisayarı yeniden başlatmak çoğu zaman küçültür.'],
  }],
  [/^(\/users|[a-z]:\/users)$/, {
    what: ['The home folders of everyone who uses this computer.', 'Bu bilgisayarı kullanan herkesin ana klasörü.'],
    after: ['Everyone’s files would be lost. Look inside.', 'Herkesin dosyaları kaybolur. İçine bak.'],
  }],
  [/^[a-z]:\/windows$/, {
    what: ['Windows itself.', 'Windows’un kendisi.'],
    after: ['Your computer needs it to run.', 'Bilgisayarının çalışması için gerekli.'],
  }],
  [/^[a-z]:\/windows\/winsxs$/, {
    what: ['Parts of Windows, kept for updates and repairs. It looks larger here than it is.', 'Güncelleme ve onarım için saklanan Windows parçaları. Burada olduğundan büyük görünür.'],
    after: ['Windows would break. Disk Cleanup removes what is no longer needed.', 'Windows bozulur. Gereksizleri Disk Temizleme kaldırır.'],
  }],
  [/^[a-z]:\/program files( \(x86\))?$/, {
    what: ['Your installed programs.', 'Kurulu programların.'],
    after: ['Remove programs on the Apps page.', 'Programları Uygulamalar sayfasından kaldır.'],
  }],
  [/^[a-z]:\/programdata$/, {
    what: ['Data that programs share between everyone who uses this computer.', 'Programların bu bilgisayarı kullanan herkes için ortak tuttuğu veriler.'],
    after: ['Programs would stop working. Look inside for what is large.', 'Programlar çalışmaz olur. İçine girip neyin büyük olduğuna bak.'],
  }],
  [/^[a-z]:\/(pagefile|swapfile)\.sys$/, {
    what: ['Space Windows uses when the memory is full.', 'Bellek dolunca Windows’un kullandığı alan.'],
    after: ['Windows manages its size and makes it again.', 'Boyutunu Windows ayarlar ve yeniden oluşturur.'],
  }],
  [/^[a-z]:\/hiberfil\.sys$/, { rule: 'hibernate' }],
  [/^[a-z]:\/windows\.old$/, { rule: 'windows_old' }],
  [/^[a-z]:\/windows\/softwaredistribution(\/download)?$/, { rule: 'win_update' }],
  [/^~\/appdata(\/(local|roaming|locallow))?$/, {
    what: ['Where your programs keep their settings and data.', 'Programlarının ayarlarını ve verilerini tuttuğu yer.'],
    after: ['Do not remove it as a whole. Look inside for what is large.', 'Bütün olarak silinmemeli. İçine girip neyin büyük olduğuna bak.'],
  }],
  [/^~\/appdata\/local\/temp$/, { rule: 'temp' }],
  [/\.(vmdk|vdi|qcow2|vhdx?|pvm|utm|vmwarevm)$/, {
    what: ['The disk of a virtual computer.', 'Sanal bir bilgisayarın diski.'],
    after: ['That computer is gone, with every file inside it.', 'O bilgisayar, içindeki bütün dosyalarla birlikte gider.'],
  }],
  [/\.(dmg|pkg|msi|iso|xip)$/, {
    what: ['A file for installing an app or a system.', 'Uygulama ya da sistem kurmaya yarayan bir dosya.'],
    after: ['What you already installed keeps working. To install again, you have to download it again.', 'Kurduğun şey çalışmaya devam eder. Yeniden kurmak istersen tekrar indirmen gerekir.'],
  }],
  [/\.(zip|rar|7z|tar|gz|tgz|xz)$/, {
    what: ['A packed archive with other files inside.', 'İçinde başka dosyalar olan sıkıştırılmış bir arşiv.'],
    after: ['Everything inside goes with it. Check whether you have unpacked it somewhere.', 'İçindekiler de gider. Daha önce bir yere açmış mısın, bir bak.'],
  }],
  [/\.log$/, {
    what: ['Notes a program wrote about what it did.', 'Bir programın ne yaptığına dair tuttuğu notlar.'],
    after: ['Usually nothing changes. You only miss it if you are looking into a problem.', 'Genelde hiçbir şey değişmez. Yalnızca bir sorunu araştırıyorsan lazım olur.'],
  }],
  [/\.(mov|mp4|m4v|mkv|avi|webm)$/, {
    what: ['A video.', 'Bir video.'],
    after: ['Nothing on your computer depends on it. If you have no other copy, the video is lost.', 'Bilgisayarında ona bağlı bir şey yok. Başka kopyası yoksa video kaybolur.'],
  }],
  [/\.(jpe?g|png|heic|tiff?|raw|dng|cr2|cr3|nef|arw|psd|psb)$/, {
    what: ['A photo or picture.', 'Bir fotoğraf ya da görsel.'],
    after: ['Nothing on your computer depends on it. If you have no other copy, it is lost.', 'Bilgisayarında ona bağlı bir şey yok. Başka kopyası yoksa kaybolur.'],
  }],
];

const HOME = /^(\/users\/(?!shared(?:\/|$))[^/]+|\/home\/[^/]+|[a-z]:\/users\/(?!public(?:\/|$))[^/]+)(?=\/|$)/;
export const plainPath = (path: string) => path.replaceAll('\\', '/').replace(/(?<=.)\/$/, '').toLowerCase().replace(HOME, '~');

export const lookup = (path: string): Known | null => KNOWN.find(([is]) => is.test(plainPath(path)))?.[1] ?? null;

/** Finds the nearest folder around `path` that is known. */
export function around(path: string): { path: string; known: Known } | null {
  const parts = path.replaceAll('\\', '/').split('/');
  while (parts.length > 1) {
    parts.pop();
    const up = parts.join('/');
    // Beyond the home folder there is nothing helpful to say.
    if (plainPath(up) === '~') return null;
    const known = up && lookup(up);
    if (known) return { path: up, known };
  }
  return null;
}
