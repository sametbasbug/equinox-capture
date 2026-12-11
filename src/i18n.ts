export type InterfaceLanguage = 'turkish'|'english';

const english = new Map<string,string>([
 ['Genel','General'],['Başlangıç','Startup'],
 ['Oturum açtığımda Capture’ı başlat','Start Capture when I sign in'],
 ['Pencere açmadan arka planda çalışır; yakalama kısayolun hazır olur.','Runs in the background so your capture shortcut is ready.'],
 ['Başlangıç ayarı bu kurulumda kullanılamıyor.','The startup setting is unavailable for this installation.'],
 ['macOS onayı gerekiyor. Sistem Ayarları → Genel → Giriş Öğeleri bölümünden Capture’a izin ver.','macOS approval required. Allow Capture in System Settings → General → Login Items.'],
 ['Windows başlangıcı engelliyor. Ayarlar → Uygulamalar → Başlangıç bölümünden Capture’a izin ver.','Windows has disabled startup. Allow Capture in Settings → Apps → Startup.'],
 ['Equinox Capture · Ayarlar','Equinox Capture · Settings'],
 ['Güncelleme','Update'],['Uygulama güncellemeleri','App updates'],
 ['Kurulu sürüm','Installed version'],['Yeni sürüm','New version'],
 ['Güncellemeleri kontrol et','Check for updates'],['Güncellemeyi kur','Install update'],
 ['Güncelleme ilerlemesi','Update progress'],['Güncellemeler kontrol ediliyor…','Checking for updates…'],
 ['Capture güncel.','Capture is up to date.'],['Güncelleme kuruluyor…','Installing update…'],
 ['Güncelleme tamamlandı.','Update installed.'],
 ['Uygulamayı kaldır','Uninstall app'],['Uygulamayı, ayarları ve indirilen OCR dillerini kaldır.','Remove the app, settings, and downloaded OCR languages.'],
 ['Equinox Capture kaldırılsın mı?','Uninstall Equinox Capture?'],
 ['Ayarların, kısayol atamaların ve indirilen OCR dilleri silinecek. Kaydettiğin ekran görüntüleri silinmez.','This removes your settings, custom shortcuts, and downloaded OCR languages. Saved screenshots are kept.'],
 ['Capture kaldırılıyor…','Uninstalling Capture…'],
 ['Bu kurulum uygulama içinden kaldırılamıyor.','This installation cannot be uninstalled from the app.'],
 ['Capture kaldırılamadı.','Could not uninstall Capture.'],
 ['Önce kayıt klasörünü Capture’ın kendi klasörünün dışına taşı.','Move the save folder outside Capture before uninstalling.'],
 ['Önce ayar değişikliklerini uygula.','Apply the settings changes first.'],
 ['En yeni tam paket kurulur. Ayarların ve OCR dillerin korunur.','Installs the latest full package and keeps your settings and OCR languages.'],
 ['Güncelleme sunucusuna ulaşılamadı.','Could not reach the update server.'],
 ['Güncellemenin imzası veya dosya doğrulaması geçersiz.','The update signature or package could not be verified.'],
 ['Güncelleme dosyası yazılamadı. Boş alanı ve izinleri kontrol et.','Could not write the update file. Check free space and permissions.'],
 ['Güncelleme kurulamadı. Mevcut sürüm korunuyor.','Could not install the update. The current version was kept.'],
 ['Yayımlanan sürüm değişti. Güncellemeleri yeniden kontrol et.','The published version changed. Check for updates again.'],
 ['Bu kurulumda otomatik güncelleme desteklenmiyor.','In-app updates are not supported for this installation.'],
 ['Bir güncelleme zaten sürüyor.','An update is already in progress.'],
 ['Ayarlar','Settings'],['Capture tercihleri','Capture preferences'],
 ['Ayar bölümleri','Settings sections'],['Kısayollar','Shortcuts'],['Seçim davranışı','Selection behavior'],
 ['Dosya ve klasör','File and folder'],['Tanıma dili','Recognition language'],['Arayüz dili','Interface language'],
 ['Yakalama sekmesinde iki kısayol için farklı tuşlar seç.','Choose different shortcuts in the Capture tab.'],
 ['Tam ekran kısayolu için Kaydetme sekmesinden bir klasör seç.','Choose a folder in the Saving tab to use the full screen shortcut.'],
 ['Uygulanmamış değişiklikler','Unapplied changes'],
 ['Pencere seç','Select window'],['Alan','Area'],['Pencere','Window'],['Yakalama modu','Capture mode'],
 ['Üzerine gel ve tıkla','Hover and click'],['Pencereler aranıyor…','Finding windows…'],
 ['Bu ekranda seçilebilir pencere bulunamadı. Alan modunu kullanabilirsin.','No selectable windows on this display. You can still select an area.'],
 ['Pencere listesi alınamadı.','Could not get the window list.'],
 ['Pencerenin üzerine gel ve düzenlemek için tıkla.','Hover over a window and click to edit it.'],
 ['Pencere kısayolunu kaydet','Record window capture shortcut'],['Hazır pencere kısayolu','Window shortcut presets'],
 ['Her işlem için farklı bir kısayol seç.','Choose a different shortcut for each action.'],
 ['Yakalama','Capture'],['Alan seçme kısayolu','Area capture shortcut'],
 ['Tek tuş veya tuş birleşimi.','Use a single key or a combination.'],
 ['Genel kısayolu kaydet','Record area capture shortcut'],['Hazır alan kısayolu','Area shortcut presets'],['Hazır tam ekran kısayolu','Full screen shortcut presets'],
 ['Hazır tuşlar','Presets'],['Varsayılan','Default'],
 ['Tam ekranı kaydet','Save full screen'],['İmlecin bulunduğu ekranı seçim açmadan kaydeder.','Save the display under the pointer without opening the selector.'],
 ['Tam ekran kısayolunu kaydet','Record full screen shortcut'],['Kaldır','Remove'],
 ['Son seçilen alanı hatırla','Remember last selection'],['Ekran düzeni değişmediyse önceki alanı yeniden seçer.','Restore the last area if the display setup is unchanged.'],
 ['Fare imlecini dahil et','Include mouse pointer'],['Yakalama anındaki sistem imlecini görüntüde gösterir.','Show the system pointer as it was at capture time.'],
 ['Seçimi bırakınca kopyala','Copy on selection'],['Çizim araçlarını açmadan görüntüyü panoya alır.','Copy the image without opening the editing tools.'],
 ['Kaydetme','Saving'],['Kayıt klasörü','Save folder'],['Kaydederken kullanılacak klasör.','Folder to use when saving captures.'],
 ['Klasör seç…','Choose folder…'],['Sistem varsayılanı','System default'],
 ['Doğrudan kaydet','Save without a prompt'],['Kaydet’e basınca dosya penceresi açılmaz.','Skip the save dialog when you click Save.'],
 ['Doğrudan kaydetmek için önce bir kayıt klasörü seç.','Choose a save folder first.'],
 ['Dosya adı','Filename'],['Yakalamaların nasıl adlandırılacağını seç.','Choose how captures are named.'],
 ['Tarih ve saat','Date and time'],['Özel ad + numara','Custom name + number'],['Özel ad','Custom name'],
 ['Klasördeki ilk boş numara eklenir.','Uses the first free number in the folder.'],
 ['Örnek dosya adı:','Example filename:'],['Dosya adı olarak geçerli bir özel ad yaz.','Enter a valid custom filename.'],
 ['Kayıt klasörü okunamadı.','Could not read the save folder.'],
 ['Bu dosya zaten var. Farklı bir ad seç.','This file already exists. Choose another name.'],
 ['Dosya biçimi','File format'],['Kalite kaybı yoksa PNG, daha küçük dosya için JPEG.','Use PNG for lossless quality or JPEG for smaller files.'],
 ['JPEG kalitesi','JPEG quality'],['Arayüz','Interface'],['Uygulama dili','App language'],
 ['Menülerin ve ayarların dilini değiştirir.','Change the language of menus and settings.'],
 ['Metin tanıma','Text recognition'],['OCR dili','OCR language'],['Metin cihazda, çevrimdışı okunur.','Text is recognized offline, on your device.'],
 ['Dil paketleri','Language packs'],['Bir kez indir, çevrimdışı kullan.','Download once and use offline.'],
 ['Japonca','Japanese'],['Korece','Korean'],['Basitleştirilmiş Çince','Simplified Chinese'],['Geleneksel Çince','Traditional Chinese'],
 ['İndir','Download'],['İndiriliyor…','Downloading…'],['İndirildi','Downloaded'],
 ['Dil indirildi. Yukarıdan seçip uygulayabilirsin.','Language downloaded. Select it above and click Apply.'],
 ['Bu OCR dilini önce Ayarlar’dan indir.','Download this OCR language in Settings first.'],
 ['OCR dil dosyası kaydedilemedi.','Could not save the OCR language file.'],
 ['Dil indirilemedi. Bağlantını kontrol edip tekrar dene.','Download failed. Check your connection and try again.'],
 ['İndirilen OCR dil dosyası doğrulanamadı.','Could not verify the downloaded OCR language file.'],
 ['Bu OCR dili zaten uygulamaya dahil.','This OCR language is already built in.'],
 ['Başka bir OCR dili indiriliyor.','Another OCR language is downloading.'],
 ['Türkçe + İngilizce','Turkish + English'],['İngilizce','English'],
 ['Varsayılana dön','Reset to defaults'],['Uygula','Apply'],['Ayarlar kaydedildi.','Settings saved.'],
 ['Tuşa bas…','Press a key…'],['Tuş ata…','Set shortcut…'],
 ['İptal etmek için Esc.','Press Esc to cancel.'],
 ['Bu kısayol kullanılamıyor. Farklı bir tuş seçebilirsin.','This shortcut is unavailable. Choose another key.'],
 ['Bu tuş tek başına atandığı için diğer uygulamalardaki normal işlevini devralabilir.','A single-key shortcut can override that key’s usual behavior in other apps.'],
 ['İki işlem için farklı kısayollar seç.','Choose different shortcuts for the two actions.'],
 ['Bu tuş alan seçmeye atanmış. Tam ekrana taşımak için alan kısayolunu değiştir.','This key is assigned to area capture. Change that shortcut to use the key for full screen.'],
 ['Bu kısayol için bir kayıt klasörü seç.','Choose a save folder to use this shortcut.'],
 ['Seçim','Select'],['Kalem','Pen'],['Ok','Arrow'],['Çizgi','Line'],['Dikdörtgen','Rectangle'],['Elips','Ellipse'],
 ['Metin','Text'],['Pikselleştir','Pixelate'],['Alan seç','Select an area'],['Sürükleyerek başla','Drag to select'],
 ['İptal','Cancel'],['Yakalama araçları','Capture tools'],['Çizim rengi','Drawing color'],
 ['Ekrana sabitle','Pin to screen'],['Görüntü sabitlendi','Image pinned'],
 ['Yeni görüntü sabitlemek için önce bir sabit görüntüyü kapat.','Close a pinned image before pinning another one.'],
 ['Görüntü sabitlenemedi.','Could not pin the image.'],
 ['Geri al','Undo'],['Yinele','Redo'],['Metni al','Copy text'],['Kaydet','Save'],['Kopyala','Copy'],['Kapat','Close'],
 ['Metin…','Text…'],['Eklenen metin','Annotation text'],['Görüntü oluşturulamadı.','Could not create the image.'],
 ['Metin okunuyor…','Reading text…'],['Görüntü indirildi','Image downloaded'],
 ['Görüntü panoya kopyalandı','Image copied to clipboard'],['Metin panoya kopyalandı','Text copied to clipboard'],
 ['Görüntü kaydedildi','Image saved'],['Bu işlem masaüstü uygulamasında kullanılabilir.','This action is available in the desktop app.'],
 ['Ekran görüntüsü geçersiz.','Invalid screenshot.'],
 ['Kayıt klasörü bulunamadı. Ayarlar’dan yeniden seç.','Save folder not found. Choose another folder in Settings.'],
 ['Görüntü kaydedilemedi. Klasöre yazma iznini kontrol et.','Could not save the image. Check the folder’s write permissions.'],
 ['Görüntü için benzersiz bir dosya adı bulunamadı.','Could not find an unused file name.'],
 ['Bir kayıt işlemi zaten açık.','A save operation is already open.'],
 ['Ayarlar’dan bir kayıt klasörü seç.','Choose a save folder in Settings.'],
 ['Kaydetme işlemi tamamlanamadı.','Could not complete the save.'],
 ['Yakalama penceresi gizlenemedi.','Could not hide the capture window.'],
 ['Kaydetme penceresi kapanırken hata oluştu.','The save dialog closed with an error.'],
 ['Dosya yolu geçersiz.','Invalid file path.'],['Görüntü kaydedilemedi.','Could not save the image.'],
 ['Kaydetme penceresi kapandı ama seçim yeniden gösterilemedi.','The save dialog closed but the selection could not be restored.'],
 ['İşlem belirtilmedi.','No action was specified.'],['Görüntü geçersiz veya çok büyük.','The image is invalid or too large.'],
 ['Görüntü okunamadı.','Could not read the image.'],['Görüntü panoya kopyalanamadı.','Could not copy the image to the clipboard.'],
 ['Bilinmeyen işlem.','Unknown action.'],['İşlem tamamlanamadı.','Could not complete the action.'],
 ['OCR başlatılamadı.','Could not start OCR.'],['OCR girişi açılamadı.','Could not open the OCR input.'],
 ['OCR tamamlanamadı.','Could not finish OCR.'],['OCR girişi tamamlanamadı.','Could not finish sending OCR input.'],
 ['OCR dil dosyalarını yükleyemedi.','OCR could not load the language files.'],
 ['Görüntü OCR motoruna gönderilemedi.','Could not send the image to OCR.'],
 ['Seçimde okunabilir metin bulunamadı.','No readable text was found in the selection.'],
 ['Türkçe ve İngilizce OCR motoru bu kurulumda hazır değil.','Offline Turkish and English OCR is not available in this installation.'],
 ['Metin panoya kopyalanamadı.','Could not copy the text to the clipboard.'],
 ['Ayarlar okunamadı.','Could not read settings.'],['Ayarlar kaydedilemedi.','Could not save settings.'],
 ['Klasör seçilemedi.','Could not choose a folder.'],['Klasör yolu geçersiz.','Invalid folder path.'],
 ['Klasör seçici kapanırken hata oluştu.','The folder picker closed with an error.'],
]);

export function translate(language:InterfaceLanguage, text:string):string {
 if(language!=='english')return text;
 const code = /^OCR işlemi görüntüyü işleyemedi \(kod: ([^)]+)\)\.$/.exec(text);
 if(code)return 'OCR could not process the image (code: '+code[1]+').';
 return english.get(text)??text;
}

type Localized = {node:Text; text:string} | {element:Element;attribute:string;text:string};
const sources = new WeakMap<Document,Localized[]>();
export function applyLanguage(language:InterfaceLanguage, doc:Document) {
 const lang=language==='english'?'en':'tr';
 if(doc.documentElement.lang===lang && sources.has(doc))return;
 let items=sources.get(doc);
 if(!items) {
  items=[];
  const walker=doc.createTreeWalker(doc.documentElement,NodeFilter.SHOW_TEXT);
  for(let node=walker.nextNode();node;node=walker.nextNode()){
   if(node.parentElement?.closest('script,style'))continue;
   const text=node.textContent?.trim()??'';
   if(english.has(text))items.push({node:node as Text,text});
  }
  for(const element of doc.querySelectorAll('[title],[aria-label],[placeholder]'))
   for(const attribute of ['title','aria-label','placeholder']){
    const text=element.getAttribute(attribute);
    if(text&&english.has(text))items.push({element,attribute,text});
   }
  sources.set(doc,items);
 }
 doc.documentElement.lang=lang;
 for(const item of items) {
  const value=translate(language,item.text);
  if('node' in item)item.node.data=value;
  else item.element.setAttribute(item.attribute,value);
 }
}
